// Types used only by this module's regression tests after the P5.5
// extraction; the production surface above stays minimal.
use xarchive_telegram::{
    CachedFileId, FileIdCacheStore, MediaKind, OutboxEntry, PlannedMediaItem,
    ReqwestTelegramTransport, RunAttemptError, SendAttemptSuccess, TelegramError,
    TelegramOutboxStore, TelegramRequest, TelegramTransport, UploadStage,
};
// These two come straight from the Telegram crate; they used to be imported by
// the parent module for planning, and only the tests call them now.
use xarchive_telegram::{plan_media_sends, plan_text_send};

#[test]
fn concurrent_journal_materialization_has_one_plan_and_one_authority_set() {
    use super::*;
    let root = std::env::temp_dir().join(format!(
        "tg-concurrent-{}-{}",
        std::process::id(),
        crate::runtime::timestamp_marker()
    ));
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("archive.sqlite3");
    let database = Database::open(&path).unwrap();
    let generation = database
        .prepare_telegram_credential_generation("telegram-bot:321", "native-ref", "t0")
        .unwrap();
    database
        .activate_telegram_credential_generation(generation, None)
        .unwrap();
    let tweet = tweet_row(&database, "concurrent-plan");
    database
        .create_archive_job("concurrent-job", tweet, "t0")
        .unwrap();
    let config = TelegramConfig {
        enabled: true,
        auto_send_on_archive: true,
        chat_id: "-100123".into(),
        ..Default::default()
    };
    let intent = ArchiveSendIntent::from_verified_config(
        tweet,
        "Tweets/concurrent-plan".into(),
        Some("hello".into()),
        vec![],
        &config,
        "telegram-bot:321",
    )
    .unwrap();
    database
        .prepare_telegram_archive_intent(&intent.to_journal_record("concurrent-job", "t0").unwrap())
        .unwrap();
    database
        .transition_telegram_archive_intent(tweet, "PREPARED", "ARCHIVED", "t1")
        .unwrap();
    drop(database);
    let barrier = Arc::new(std::sync::Barrier::new(2));
    let handles: Vec<_> = (0..2)
        .map(|_| {
            let path = path.clone();
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                let database = Database::open(path).unwrap();
                barrier.wait();
                queue_persisted_archive_sends(&database, tweet, "t2")
            })
        })
        .collect();
    let results: Vec<_> = handles
        .into_iter()
        .map(|handle| handle.join().unwrap())
        .collect();
    // SQLite may reject a competing deferred writer. Retrying is safe and
    // must converge to the same identity without partial materialization.
    assert!(results.iter().any(Result::is_ok));
    let database = Database::open(&path).unwrap();
    let ids = queue_persisted_archive_sends(&database, tweet, "t3").unwrap();
    assert_eq!(ids.len(), 1);
    for result in results.into_iter().flatten() {
        assert_eq!(result, ids);
    }
    assert!(
        database
            .telegram_resume_authorized(generation, ids[0])
            .unwrap()
    );
    assert_eq!(database.list_all_outbox_for_tweet(tweet).unwrap().len(), 1);
    drop(database);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn journal_restart_sends_once_and_api_failure_preserves_local_archive() {
    use super::*;
    for failure in [false, true] {
        let root = std::env::temp_dir().join(format!(
            "123456-{failure}-{}-{}",
            std::process::id(),
            crate::runtime::timestamp_marker()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("archive.sqlite3");
        let database = Database::open(&path).unwrap();
        let tweet = database
            .insert_tweet(
                "123456",
                "https://x.com/a/status/123456",
                "post",
                "archived",
                "t0",
            )
            .unwrap();
        database
            .create_archive_job("chain-job", tweet, "t0")
            .unwrap();
        let generation = database
            .prepare_telegram_credential_generation("telegram-bot:123", "native-ref", "t0")
            .unwrap();
        database
            .activate_telegram_credential_generation(generation, None)
            .unwrap();
        let raw = serde_json::json!({"tweet_id":"123456", "tweet_url":"https://x.com/a/status/123456", "text":"hello", "media":[]});
        let files = FileStore::new(root.join("archive")).unwrap();
        let result = crate::archive::SidecarArchiveResult {
            metadata: raw.clone(),
            files: vec![],
            #[cfg(any(target_os = "linux", windows))]
            retained_aria2: None,
        };
        let config = TelegramConfig {
            enabled: true,
            auto_send_on_archive: true,
            chat_id: "-100123".into(),
            ..Default::default()
        };
        let intent = crate::archive::capture_completed_intent(
            &database,
            &files,
            "chain-job",
            tweet,
            "123456",
            &result,
            std::path::Path::new("Tweets/123456"),
            "2026-10-04T00:00:00Z",
            &config,
        )
        .unwrap();
        let archive_dir = root.join("archive/Tweets/123456");
        std::fs::create_dir_all(&archive_dir).unwrap();
        let metadata = xarchive_core::ArchiveMetadata {
            schema_version: 1,
            tweet_id: "123456".into(),
            url: "https://x.com/a/status/123456".into(),
            tweet_type: "post".into(),
            author: xarchive_core::ArchiveAuthor {
                user_id: None,
                username: None,
                display_name: None,
            },
            created_at: None,
            text: "hello".into(),
            media: Vec::new(),
            archived_at: "2026-10-04T00:00:00Z".into(),
            reply_to: None,
            quoted_tweet: None,
        };
        std::fs::write(
            archive_dir.join("tweet.json"),
            serde_json::to_vec_pretty(&metadata).unwrap(),
        )
        .unwrap();
        std::fs::write(archive_dir.join("tweet.txt"), "hello\n").unwrap();
        let mut database = database;
        database.prepare_telegram_archive_intent(&intent).unwrap();
        for state in [
            xarchive_core::JobState::Validating,
            xarchive_core::JobState::MetadataReady,
            xarchive_core::JobState::Downloading,
            xarchive_core::JobState::Downloaded,
        ] {
            database
                .transition_job("chain-job", state, "2026-10-04T00:00:00Z")
                .unwrap();
        }
        database
            .transition_telegram_archive_intent(
                tweet,
                "PREPARED",
                "ARCHIVED",
                "2026-10-04T00:00:00Z",
            )
            .unwrap();
        drop(database);
        let database = Database::open(&path).unwrap();
        let files = FileStore::new(root.join("archive")).unwrap();
        let body = if failure {
            r#"{"ok":false,"error_code":403,"description":"forbidden"}"#
        } else {
            r#"{"ok":true,"result":{"message_id":42,"chat":{"id":-100123}}}"#
        };
        let (endpoint, server) = confirmed_server(body);
        let mut sender_config = config;
        sender_config.endpoint_mode = xarchive_telegram::EndpointMode::Local;
        sender_config.api_base = endpoint;
        let transport = ReqwestTelegramTransport::with_api_endpoint(
            sender_config.endpoint().unwrap(),
            Duration::from_secs(2),
            None,
        )
        .unwrap();
        let mut secrets = xarchive_telegram::MemorySecretStore::default();
        xarchive_telegram::SecretStore::set(&mut secrets, "native-ref", "123:fixture").unwrap();
        let summary = block_on(run_active_archived_sends(
            &database,
            &files,
            &transport,
            &secrets,
            &sender_config,
            |_, _| {},
        ))
        .unwrap();
        assert_eq!(summary.claimed, 1);
        let request = server.join().unwrap();
        assert!(!request.is_empty());
        let rows = database.list_all_outbox_for_tweet(tweet).unwrap();
        assert_eq!(
            rows[0].state,
            if failure {
                OutboxState::FailedPermanent
            } else {
                OutboxState::Sent
            }
        );
        assert_eq!(
            database.job_state("chain-job").unwrap(),
            xarchive_core::JobState::Downloaded
        );
        assert!(root.join("archive/Tweets/123456/tweet.json").is_file());
        assert_eq!(
            block_on(run_active_archived_sends(
                &database,
                &files,
                &transport,
                &secrets,
                &sender_config,
                |_, _| {}
            ))
            .unwrap()
            .claimed,
            0
        );
        drop(database);
        drop(files);
        drop(transport);
        std::fs::remove_dir_all(root).unwrap();
    }
}
#[test]
fn new_journal_rows_are_authorized_but_replay_never_grants_after_rotation() {
    use super::*;
    let database = Database::open_in_memory().unwrap();
    let first = database
        .prepare_telegram_credential_generation("telegram-bot:123", "first", "t0")
        .unwrap();
    database
        .activate_telegram_credential_generation(first, None)
        .unwrap();
    let tweet_id = tweet_row(&database, "new-authority");
    database
        .create_archive_job("new-authority-job", tweet_id, "t0")
        .unwrap();
    let config = TelegramConfig {
        enabled: true,
        auto_send_on_archive: true,
        chat_id: "-100123".into(),
        ..Default::default()
    };
    let intent = ArchiveSendIntent::from_verified_config(
        tweet_id,
        "Tweets/new-authority".into(),
        Some("message".into()),
        vec![],
        &config,
        "telegram-bot:123",
    )
    .unwrap();
    database
        .prepare_telegram_archive_intent(
            &intent.to_journal_record("new-authority-job", "t0").unwrap(),
        )
        .unwrap();
    database
        .transition_telegram_archive_intent(tweet_id, "PREPARED", "ARCHIVED", "t1")
        .unwrap();
    let ids = queue_persisted_archive_sends(&database, tweet_id, "t2").unwrap();
    assert!(database.telegram_resume_authorized(first, ids[0]).unwrap());
    let second = database
        .prepare_telegram_credential_generation("telegram-bot:123", "second", "t3")
        .unwrap();
    database
        .activate_telegram_credential_generation(second, Some(first))
        .unwrap();
    assert_eq!(
        queue_persisted_archive_sends(&database, tweet_id, "t4").unwrap(),
        ids
    );
    assert!(!database.telegram_resume_authorized(second, ids[0]).unwrap());
}
use super::*;

use std::io::{Read as _, Write as _};

use xarchive_storage::{Database, FileStore};
use xarchive_telegram::OutboxState;

/// A one-shot loopback server answering with `body`, so the sender path can
/// be exercised without touching the real Bot API.
fn confirmed_server(body: &'static str) -> (String, std::thread::JoinHandle<Vec<u8>>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind the loopback listener");
    let address = format!("http://{}", listener.local_addr().expect("local address"));
    let handle = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accepted a request");
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("read timeout");
        let mut received = Vec::new();
        let mut buffer = [0_u8; 4096];
        while let Ok(count) = stream.read(&mut buffer) {
            if count == 0 {
                break;
            }
            received.extend_from_slice(&buffer[..count]);
            if received.len() >= expected_request_length(&received) {
                break;
            }
        }
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(response.as_bytes());
        let _ = stream.flush();
        received
    });
    (address, handle)
}

/// Total request length when the body length is known from the headers.
fn expected_request_length(received: &[u8]) -> usize {
    let text = String::from_utf8_lossy(received);
    let Some(headers) = text.split("\r\n\r\n").next() else {
        return usize::MAX;
    };
    let lower = headers.to_ascii_lowercase();
    match lower.lines().find_map(|line| {
        line.strip_prefix("content-length:")
            .and_then(|value| value.trim().parse::<usize>().ok())
    }) {
        Some(length) => text
            .find("\r\n\r\n")
            .map_or(usize::MAX, |index| index + 4 + length),
        // A chunked body is read until the client closes its side.
        None => usize::MAX,
    }
}

fn configured() -> TelegramConfig {
    TelegramConfig {
        enabled: true,
        auto_send_on_archive: true,
        chat_id: "-100777".to_owned(),
        ..TelegramConfig::default()
    }
}

#[test]
fn candidate_activation_preserves_active_secret_on_stale_generation() {
    use xarchive_telegram::{MemorySecretStore, SecretStore, TelegramResponse};
    struct VerifiedTransport;
    impl TelegramTransport for VerifiedTransport {
        fn send(
            &self,
            _: &BotToken,
            request: TelegramRequest,
        ) -> Result<TelegramResponse, TelegramError> {
            assert_eq!(request, TelegramRequest::GetMe);
            Ok(serde_json::from_value(
                serde_json::json!({"ok":true,"result":{"id":42,"is_bot":true}}),
            )
            .expect("response"))
        }
    }
    let database = Database::open_in_memory().expect("database");
    let mut store = MemorySecretStore::default();
    let first = activate_verified_credential(
        &database,
        &mut store,
        &VerifiedTransport,
        "old-token",
        "secret/old",
        None,
        "t0",
    )
    .expect("activate");
    assert!(
        activate_verified_credential(
            &database,
            &mut store,
            &VerifiedTransport,
            "new-token",
            "secret/stale",
            None,
            "t1"
        )
        .is_err()
    );
    assert_eq!(store.get("secret/old").unwrap(), Some("old-token".into()));
    assert_eq!(store.get("secret/stale").unwrap(), None);
    assert_eq!(
        database
            .active_telegram_credential_generation()
            .unwrap()
            .unwrap()
            .0,
        first
    );
    let intent = ArchiveSendIntent {
        tweet_row_id: tweet_row(&database, "rotation-policy"),
        archive_directory: "archive".into(),
        metadata_text: Some("message".into()),
        media: Vec::new(),
        plan_version: 1,
        bot_identity: "telegram-bot:42".into(),
        chat_id: "-100".into(),
        message_thread_id: None,
        config_revision: 1,
    };
    let ids = queue_archive_sends(&database, &intent, "t2").expect("queue");
    use crate::config::CredentialRotationResumePolicy;
    let second = activate_verified_credential_with_policy(
        &database,
        &mut store,
        &VerifiedTransport,
        "new-token",
        "secret/new",
        Some(first),
        CredentialRotationResumePolicy::Confirm,
        "t2",
    )
    .expect("rotate");
    assert_ne!(first, second);
    assert_eq!(store.get("secret/new").unwrap(), Some("new-token".into()));
    assert!(
        apply_credential_resume_policy(
            &database,
            second,
            Some("telegram-bot:43"),
            CredentialRotationResumePolicy::Automatic,
            "t3"
        )
        .unwrap()
        .is_empty()
    );
    assert_eq!(
        apply_credential_resume_policy(
            &database,
            second,
            Some("telegram-bot:42"),
            CredentialRotationResumePolicy::Confirm,
            "t3"
        )
        .unwrap(),
        ids
    );
    assert!(!database.telegram_resume_authorized(second, ids[0]).unwrap());
    assert_eq!(
        apply_credential_resume_policy(
            &database,
            second,
            Some("telegram-bot:42"),
            CredentialRotationResumePolicy::Automatic,
            "t4"
        )
        .unwrap(),
        ids
    );
    // Changing the setting cannot retroactively authorize a captured
    // confirmation decision. An explicit confirmation is required.
    assert!(!database.telegram_resume_authorized(second, ids[0]).unwrap());
    database
        .authorize_telegram_resume(second, &ids, "t5")
        .unwrap();
    assert!(database.telegram_resume_authorized(second, ids[0]).unwrap());
    assert_eq!(
        database
            .active_telegram_credential_generation()
            .unwrap()
            .unwrap()
            .0,
        second
    );
}

#[test]
fn caption_layout_is_versioned_and_preserves_existing_media_text() {
    let database = Database::open_in_memory().unwrap();
    let tweet = tweet_row(&database, "caption-layout");
    let mut item = photo_plan("photo", "sha");
    item.caption = None;
    let mut intent = test_intent(&configured(), tweet, "archive", Some("正文"), vec![item]);
    intent.plan_version = 2;
    assert_eq!(archive_plan_entries(&intent, "t0").unwrap().len(), 2);
    intent.plan_version = 3;
    let entries = archive_plan_entries(&intent, "t0").unwrap();
    assert_eq!(entries.len(), 1);
    let payload: SendPayload = serde_json::from_str(&entries[0].payload_json).unwrap();
    match payload {
        SendPayload::Media { items, .. } => {
            assert_eq!(items[0].caption.as_deref(), Some("正文"))
        }
        _ => panic!("expected combined media"),
    }
    intent.media[0].caption = Some("original caption".into());
    assert_eq!(archive_plan_entries(&intent, "t0").unwrap().len(), 2);
    intent.media[0].caption = None;
    intent.metadata_text = Some("字".repeat(xarchive_telegram::TELEGRAM_CAPTION_LIMIT + 1));
    assert_eq!(archive_plan_entries(&intent, "t0").unwrap().len(), 2);
}

#[test]
fn long_archive_text_is_split_into_stable_ordered_units() {
    let database = Database::open_in_memory().unwrap();
    let tweet_id = tweet_row(&database, "long-text");
    let text = "字".repeat(xarchive_telegram::TELEGRAM_TEXT_LIMIT + 1);
    let mut intent = test_intent(&configured(), tweet_id, "archive", Some(&text), vec![]);
    let legacy = archive_plan_entries(&intent, "t0").unwrap();
    assert_eq!(legacy.len(), 1);
    assert_eq!(
        legacy[0].idempotency_key,
        format!("tweet-{tweet_id}:metadata")
    );
    intent.plan_version = 2;
    let entries = archive_plan_entries(&intent, "t0").unwrap();
    assert_eq!(entries.len(), 2);
    for (index, entry) in entries.iter().enumerate() {
        assert_eq!(entry.plan_order, index as i64);
        assert_eq!(
            entry.idempotency_key,
            format!("tweet-{tweet_id}:metadata:{index}")
        );
    }
    let ids = queue_archive_sends(&database, &intent, "t0").unwrap();
    assert_eq!(queue_archive_sends(&database, &intent, "t1").unwrap(), ids);
    let rows = database.list_outbox_for_tweet("bot-a", tweet_id).unwrap();
    let restored: String = rows
        .iter()
        .map(|row| match restore_payload_from_entry(row).unwrap() {
            SendPayload::Message { text, .. } => {
                assert!(text.chars().count() <= xarchive_telegram::TELEGRAM_TEXT_LIMIT);
                text
            }
            _ => panic!("expected text"),
        })
        .collect();
    assert_eq!(restored, text);
}

#[test]
fn persisted_archive_plan_rejects_corrupt_and_unknown_snapshots_without_progress() {
    for (label, media_json, plan_version) in [
        ("invalid-json", "{", 1),
        ("invalid-shape", "{}", 1),
        ("unknown-version", "[]", 99),
    ] {
        let database = Database::open_in_memory().expect("database");
        let tweet_id = tweet_row(&database, label);
        database
            .create_archive_job(label, tweet_id, "t0")
            .expect("job");
        let record = xarchive_storage::TelegramArchiveIntentRecord {
            job_id: label.into(),
            tweet_row_id: tweet_id,
            archive_directory: "archive".into(),
            state: "PREPARED".into(),
            metadata_text: Some("message".into()),
            media_json: media_json.into(),
            bot_identity: Some("bot".into()),
            chat_id: Some("-100".into()),
            message_thread_id: None,
            config_revision: Some(1),
            plan_version,
            created_at: "t0".into(),
            updated_at: "t0".into(),
        };
        database
            .prepare_telegram_archive_intent(&record)
            .expect("prepare");
        database
            .transition_telegram_archive_intent(tweet_id, "PREPARED", "ARCHIVED", "t1")
            .expect("archive");
        assert!(
            queue_persisted_archive_sends(&database, tweet_id, "t2").is_err(),
            "{label}"
        );
        assert!(
            database
                .list_outbox_for_tweet("bot", tweet_id)
                .expect("rows")
                .is_empty(),
            "{label}"
        );
        let stored = database
            .telegram_archive_intent(tweet_id)
            .expect("journal")
            .expect("intent");
        assert_eq!(stored.state, "ARCHIVED", "{label}");
        assert_eq!(stored.updated_at, "t1", "{label}");
        let results = reconcile_archived_send_intents(&database, "t3").expect("scan");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].0, tweet_id);
        assert!(results[0].1.is_err());
    }
}

#[test]
fn persisted_archive_plan_is_atomic_and_replayable() {
    let database = Database::open_in_memory().expect("database");
    let tweet_id = tweet_row(&database, "persisted-plan");
    database
        .create_archive_job("persisted-job", tweet_id, "t0")
        .expect("job");
    let record = xarchive_storage::TelegramArchiveIntentRecord {
        job_id: "persisted-job".into(),
        tweet_row_id: tweet_id,
        archive_directory: "archive".into(),
        state: "PREPARED".into(),
        metadata_text: Some("captured message".into()),
        media_json: "[]".into(),
        bot_identity: Some("original-bot".into()),
        chat_id: Some("-100-original".into()),
        message_thread_id: Some(42),
        config_revision: Some(7),
        plan_version: 1,
        created_at: "t0".into(),
        updated_at: "t0".into(),
    };
    database
        .prepare_telegram_archive_intent(&record)
        .expect("prepare");
    assert!(queue_persisted_archive_sends(&database, tweet_id, "t1").is_err());
    assert!(
        reconcile_archived_send_intents(&database, "t1")
            .expect("scan")
            .is_empty()
    );
    assert!(
        database
            .list_outbox_for_tweet("original-bot", tweet_id)
            .expect("rows")
            .is_empty()
    );
    database
        .transition_telegram_archive_intent(tweet_id, "PREPARED", "ARCHIVED", "t1")
        .expect("archive");
    let ids = queue_persisted_archive_sends(&database, tweet_id, "t2").expect("queue");
    assert_eq!(ids.len(), 1);
    assert!(
        reconcile_archived_send_intents(&database, "t2")
            .expect("scan")
            .is_empty()
    );
    assert_eq!(
        queue_persisted_archive_sends(&database, tweet_id, "t3").expect("replay"),
        ids
    );
    let rows = database
        .list_outbox_for_tweet("original-bot", tweet_id)
        .expect("rows");
    assert_eq!(rows[0].chat_id, "-100-original");
    assert_eq!(rows[0].message_thread_id, Some(42));
    assert_eq!(rows[0].config_version, 7);
    assert_eq!(
        database
            .telegram_archive_intent(tweet_id)
            .expect("journal")
            .expect("intent")
            .state,
        "QUEUED"
    );
}

#[tokio::test]
async fn heartbeat_renews_a_pending_attempt_before_its_original_deadline() {
    let database = Database::open_in_memory().expect("database");
    let tweet_id = tweet_row(&database, "heartbeat");
    let config = configured();
    queue_archive_sends(
        &database,
        &test_intent(&config, tweet_id, "archive", Some("message"), vec![]),
        "2026-10-04T00:00:00Z",
    )
    .expect("queue");
    database
        .claim_due_outbox(
            "bot-a",
            "heartbeat-claim",
            "2026-10-04T00:00:00Z",
            "2026-10-04T00:00:02Z",
        )
        .expect("claim")
        .expect("row");
    let attempt = async {
        tokio::time::sleep(Duration::from_millis(20)).await;
        Err(RunAttemptError::StaleClaim)
    };
    let _ = with_claim_heartbeat_interval(
        &database,
        "heartbeat-claim",
        &|| "2026-10-04T00:00:01Z".to_owned(),
        attempt,
        Duration::from_millis(1),
    )
    .await;
    let row = database
        .list_outbox_for_tweet("bot-a", tweet_id)
        .expect("rows")
        .remove(0);
    assert_eq!(
        row.claim_expires_at.as_deref(),
        Some("2026-10-04T00:05:01Z")
    );
    assert_eq!(row.state, xarchive_telegram::OutboxState::InFlight);
}

#[tokio::test]
async fn heartbeat_loss_drops_pending_attempt_without_polling_it_to_completion() {
    let database = Database::open_in_memory().expect("database");
    let completed = std::sync::atomic::AtomicBool::new(false);
    let attempt = async {
        tokio::time::sleep(Duration::from_secs(10)).await;
        completed.store(true, std::sync::atomic::Ordering::SeqCst);
        Err(RunAttemptError::StaleClaim)
    };
    let result = tokio::time::timeout(
        Duration::from_secs(2),
        with_claim_heartbeat_interval(
            &database,
            "missing-claim",
            &|| "2026-10-04T00:00:00Z".to_owned(),
            attempt,
            Duration::from_millis(1),
        ),
    )
    .await
    .expect("heartbeat must stop pending attempt");
    assert!(matches!(result, Err(RunAttemptError::StaleClaim)));
    assert!(!completed.load(std::sync::atomic::Ordering::SeqCst));
}

#[tokio::test]
async fn heartbeat_storage_error_stops_the_attempt_and_is_not_retried() {
    // A failing durable store must end the driver on the first error.
    // Retrying the renewal would keep an unbounded timer alive and hide a
    // broken database behind a slow, silent stall.
    let database = Database::open_in_memory().expect("database");
    // Dropping the table makes every renewal fail with a real SQL error
    // rather than a synthetic flag, so the test exercises the same
    // `Result<bool, SendStateError>` path production uses.
    database
        .execute_batch("DROP TABLE telegram_outbox")
        .expect("drop outbox");
    let completed = std::sync::atomic::AtomicBool::new(false);
    let attempt = async {
        tokio::time::sleep(Duration::from_secs(10)).await;
        completed.store(true, std::sync::atomic::Ordering::SeqCst);
        Err(RunAttemptError::StaleClaim)
    };
    let result = tokio::time::timeout(
        Duration::from_secs(2),
        with_claim_heartbeat_interval(
            &database,
            "storage-error-claim",
            &|| "2026-10-04T00:00:00Z".to_owned(),
            attempt,
            Duration::from_millis(1),
        ),
    )
    .await
    .expect("a storage error must end the driver without waiting for the attempt");
    assert!(
        matches!(result, Err(RunAttemptError::Store(_))),
        "a store failure must not be reported as a lost claim: {result:?}"
    );
    assert!(
        !completed.load(std::sync::atomic::Ordering::SeqCst),
        "the pending attempt must be dropped, never polled to completion"
    );
}

#[test]
fn an_unusable_file_cache_stops_the_row_without_claiming_it_sent() {
    // The bounded policy for a storage failure is "stop", and it applies
    // before the request as well as after it. With the cache table gone the
    // send must not proceed on a guessed identifier, and the row must not be
    // reported as sent; it stays claimable so a later run can replan it.
    let database = Database::open_in_memory().expect("database");
    let tweet_id = tweet_row(&database, "cache-store-failure");
    let config = configured();
    let media_path =
        std::env::temp_dir().join(format!("tg-cache-store-{}.jpg", std::process::id()));
    std::fs::write(&media_path, b"data").expect("write media");
    let intent = test_intent(
        &config,
        tweet_id,
        "archive",
        // No caption text: the batch must contain exactly the one media
        // row, so the injected failure cannot be masked by a second entry.
        None,
        vec![photo_plan("cache-store", "sha-cache-store")],
    );
    queue_archive_sends(&database, &intent, "2026-10-01T00:00:00Z").expect("queue");
    // Only the cache table is removed, so claiming still works and the
    // failure lands on the cache read the send depends on.
    database
        .execute_batch("DROP TABLE telegram_file_cache")
        .expect("drop cache");
    // A non-blocking listener stands in for the Bot API: if the send had
    // proceeded, `accept` would succeed.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    listener.set_nonblocking(true).expect("non-blocking");
    let transport = ReqwestTelegramTransport::with_test_endpoint(format!(
        "http://{}",
        listener.local_addr().expect("local address")
    ))
    .expect("transport");
    let payload = SendPayload::Media {
        chat_id: config.chat_id.clone(),
        message_thread_id: config.message_thread_id,
        items: vec![PlannedMediaItem {
            file_path: media_path.clone(),
            ..photo_plan("cache-store", "sha-cache-store")
        }],
    };
    let summary = block_on(run_due_sends(
        &database,
        &transport,
        &BotToken::new("1234:TEST").expect("token"),
        &config,
        "bot-a",
        "2026-10-01T00:00:01Z",
        |_| Some(payload.clone()),
        |_, _| {},
    ))
    .expect("a deferred row is not a batch-level storage failure");
    assert_eq!(summary.sent, 0, "nothing may be reported as sent");
    assert_eq!(summary.unknown, 0, "no request left the process");
    assert_eq!(summary.deferred, 1, "the row waits for a later attempt");
    // The Bot API was never contacted: the send stopped at the cache read.
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock,
        "an unusable cache must stop the row before any request"
    );
    std::fs::remove_file(media_path).expect("cleanup");
}

fn test_intent(
    config: &TelegramConfig,
    tweet_id: i64,
    archive_directory: &str,
    metadata_text: Option<&str>,
    media: Vec<PlannedMediaItem>,
) -> ArchiveSendIntent {
    ArchiveSendIntent {
        tweet_row_id: tweet_id,
        archive_directory: archive_directory.to_owned(),
        metadata_text: metadata_text.map(str::to_owned),
        media,
        plan_version: 1,
        bot_identity: "bot-a".to_owned(),
        chat_id: config.chat_id.clone(),
        message_thread_id: config.message_thread_id,
        config_revision: config.revision,
    }
}

fn topic_intent(
    config: &TelegramConfig,
    tweet_id: i64,
    media: Vec<PlannedMediaItem>,
) -> ArchiveSendIntent {
    ArchiveSendIntent {
        tweet_row_id: tweet_id,
        archive_directory: "archive".to_owned(),
        metadata_text: Some("topic message".to_owned()),
        media,
        plan_version: 1,
        bot_identity: "bot-a".to_owned(),
        chat_id: config.chat_id.clone(),
        message_thread_id: Some(42),
        config_revision: config.revision,
    }
}

/// A tweet row an outbox entry can reference, matching its row id.
///
/// The outbox keeps a foreign key to `tweets(id)`, so a test must own the
/// tweet whose sends it queues.
fn tweet_row(database: &Database, label: &str) -> i64 {
    database
        .insert_tweet(
            &format!("tg-{label}"),
            &format!("https://x.com/a/status/tg-{label}"),
            "post",
            "archived",
            "2026-10-01T00:00:00Z",
        )
        .expect("tweet row")
}

/// Runs a future to completion.
///
/// A blocking Bot API client must be constructed outside any runtime
/// context, so tests drive the async sender from a runtime of their own
/// and drop it afterwards.
fn block_on<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(future)
}

fn photo_plan(name: &str, sha: &str) -> PlannedMediaItem {
    PlannedMediaItem {
        media_kind: MediaKind::Photo,
        file_path: format!("archive/media/{name}.jpg").into(),
        file_name: format!("{name}.jpg"),
        mime_type: Some("image/jpeg".to_owned()),
        caption: None,
        content_sha256: Some(sha.to_owned()),
        size_bytes: Some(9),
    }
}

fn outbox_entry(
    database: &Database,
    tweet_id: i64,
    sha: &str,
    archive_directory: &str,
    media_path: &str,
) -> OutboxEntry {
    let plan = plan_media_sends(
        "-100777",
        None,
        vec![PlannedMediaItem {
            file_path: media_path.into(),
            ..photo_plan("first", sha)
        }],
        &format!("tweet-{tweet_id}:media"),
    )
    .remove(0);
    let entry = plan
        .to_outbox_entry(
            "bot-a",
            archive_directory,
            Some(tweet_id),
            1,
            1,
            0,
            "2026-10-01T00:00:00Z",
        )
        .expect("snapshot");
    database.enqueue_outbox(entry).expect("persist snapshot");
    database
        .list_outbox_for_tweet("bot-a", tweet_id)
        .expect("outbox rows")
        .into_iter()
        .next()
        .expect("entry")
}

#[test]
fn archive_intent_route_inheritance_does_not_leak_default_topic() {
    use xarchive_core::{ArchiveAuthor, ArchiveMetadata};
    use xarchive_storage::TelegramRouteTarget;

    let mut cfg = configured();
    cfg.chat_id = "-100777".to_owned();
    cfg.message_thread_id = Some(42);
    let metadata = ArchiveMetadata {
        schema_version: 1,
        tweet_id: "123".into(),
        url: "https://x.com/alice/status/123".into(),
        tweet_type: "post".into(),
        author: ArchiveAuthor {
            user_id: Some("1".into()),
            username: Some("alice".into()),
            display_name: Some("Alice".into()),
        },
        text: "hello".into(),
        created_at: None,
        archived_at: "2026-12-10T00:00:00Z".into(),
        reply_to: None,
        quoted_tweet: None,
        media: Vec::new(),
    };

    // No route -> uses default chat_id and default message_thread_id.
    let default_intent = ArchiveSendIntent::from_archive_metadata_with_tags_and_route(
        1,
        "alice/123".into(),
        &metadata,
        &[],
        None,
        &cfg,
        "bot-1",
    )
    .expect("default intent");
    assert_eq!(default_intent.chat_id, "-100777");
    assert_eq!(default_intent.message_thread_id, Some(42));

    // Only target_chat_id -> clears message_thread_id (does NOT leak 42).
    let chat_only = TelegramRouteTarget {
        target_chat_id: Some("-100999".into()),
        message_thread_id: None,
        rule_id: 1,
    };
    let chat_only_intent = ArchiveSendIntent::from_archive_metadata_with_tags_and_route(
        1,
        "alice/123".into(),
        &metadata,
        &[],
        Some(&chat_only),
        &cfg,
        "bot-1",
    )
    .expect("chat-only intent");
    assert_eq!(chat_only_intent.chat_id, "-100999");
    assert_eq!(chat_only_intent.message_thread_id, None);

    // Only message_thread_id -> inherits default chat_id.
    let topic_only = TelegramRouteTarget {
        target_chat_id: None,
        message_thread_id: Some(99),
        rule_id: 2,
    };
    let topic_only_intent = ArchiveSendIntent::from_archive_metadata_with_tags_and_route(
        1,
        "alice/123".into(),
        &metadata,
        &[],
        Some(&topic_only),
        &cfg,
        "bot-1",
    )
    .expect("topic-only intent");
    assert_eq!(topic_only_intent.chat_id, "-100777");
    assert_eq!(topic_only_intent.message_thread_id, Some(99));
}

#[path = "tests_delivery.rs"]
mod delivery_tests;
