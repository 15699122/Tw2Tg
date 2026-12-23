use super::super::*;
use super::*;

#[test]
fn archived_snapshot_resolves_against_archive_facts_and_rejects_unsafe_paths() {
    let root = std::env::temp_dir().join(format!("tg-resolve-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let media_dir = root.join("archive/media");
    std::fs::create_dir_all(&media_dir).expect("archive directory");
    let media_path = media_dir.join("first.jpg");
    std::fs::write(&media_path, b"image").expect("media");
    let digest = FileStore::sha256(&media_path).expect("digest");
    let database = Database::open_in_memory().expect("database");
    let tweet_id = tweet_row(&database, "restore");
    database
        .update_tweet_metadata(
            tweet_id,
            &xarchive_core::ArchiveMetadata {
                schema_version: 1,
                tweet_id: "tg-restore".into(),
                url: "https://x.com/a/status/tg-restore".into(),
                tweet_type: "post".into(),
                author: xarchive_core::ArchiveAuthor {
                    user_id: None,
                    username: None,
                    display_name: None,
                },
                created_at: None,
                text: String::new(),
                media: Vec::new(),
                archived_at: "2026-10-01T00:00:00Z".into(),
                reply_to: None,
                quoted_tweet: None,
            },
            "archive",
        )
        .expect("archive metadata");
    database
        .insert_media(
            tweet_id,
            &xarchive_core::ArchiveMedia {
                index: 1,
                media_id: Some("first".into()),
                media_type: "photo".into(),
                file: "media/first.jpg".into(),
                mime_type: Some("image/jpeg".into()),
                size_bytes: 5,
                sha256: digest.clone(),
            },
            "2026-10-01T00:00:00Z",
        )
        .expect("media fact");
    let entry = outbox_entry(
        &database,
        tweet_id,
        &digest,
        "archive",
        "archive/media/first.jpg",
    );
    let files = FileStore::new(&root).expect("file store");
    assert_eq!(
        entry.media_reference.as_deref(),
        Some("archive/media/first.jpg")
    );
    let restored = resolve_archived_payload(&database, &entry, &files).expect("resolved");
    let SendPayload::Media { items, .. } = restored else {
        panic!("media payload expected");
    };
    assert_eq!(items[0].file_path, media_path);

    let mut unsafe_entry = entry.clone();
    unsafe_entry.payload_json = unsafe_entry
        .payload_json
        .as_deref()
        .expect("snapshot JSON")
        .replace("media/first.jpg", "../../outside.jpg")
        .into();
    assert!(resolve_archived_payload(&database, &unsafe_entry, &files).is_none());

    #[cfg(unix)]
    {
        let outside = root.with_extension("outside");
        std::fs::create_dir_all(&outside).expect("outside");
        std::fs::write(outside.join("linked.jpg"), b"image").expect("outside file");
        std::os::unix::fs::symlink(&outside, media_dir.join("linked")).expect("symlink");
        let mut linked_entry = entry.clone();
        let mut linked_payload: SendPayload =
            serde_json::from_str(entry.payload_json.as_deref().unwrap()).unwrap();
        if let SendPayload::Media { items, .. } = &mut linked_payload {
            items[0].file_path = "archive/media/linked/linked.jpg".into();
        }
        linked_entry.payload_json = Some(serde_json::to_string(&linked_payload).unwrap());
        let linked_fact = xarchive_core::ArchiveMedia {
            index: 2,
            media_id: Some("linked".into()),
            media_type: "photo".into(),
            file: "media/linked/linked.jpg".into(),
            mime_type: Some("image/jpeg".into()),
            size_bytes: 5,
            sha256: digest.clone(),
        };
        database
            .insert_media(tweet_id, &linked_fact, "2026-10-01T00:00:00Z")
            .expect("linked media fact");
        assert!(resolve_archived_payload(&database, &linked_entry, &files).is_none());
        let _ = std::fs::remove_dir_all(outside);
    }

    let traversal_database = Database::open_in_memory().expect("traversal database");
    let traversal_tweet = tweet_row(&traversal_database, "traversal");
    traversal_database
        .update_tweet_metadata(
            traversal_tweet,
            &xarchive_core::ArchiveMetadata {
                schema_version: 1,
                tweet_id: "tg-traversal".into(),
                url: "https://x.com/a/status/tg-traversal".into(),
                tweet_type: "post".into(),
                author: xarchive_core::ArchiveAuthor {
                    user_id: None,
                    username: None,
                    display_name: None,
                },
                created_at: None,
                text: String::new(),
                media: Vec::new(),
                archived_at: "2026-10-01T00:00:00Z".into(),
                reply_to: None,
                quoted_tweet: None,
            },
            "../escape",
        )
        .expect("set unsafe archive fact");
    // The snapshot was queued while the committed directory was still safe;
    // the persisted fact is now stale and unsafe, and recovery must reject
    // it instead of resolving media outside the archive root.
    let traversal_entry = outbox_entry(
        &traversal_database,
        traversal_tweet,
        &digest,
        "archive",
        "archive/media/first.jpg",
    );
    assert!(resolve_archived_payload(&traversal_database, &traversal_entry, &files).is_none());

    let unarchived = tweet_row(&database, "unarchived");
    let missing_entry = outbox_entry(
        &database,
        unarchived,
        &digest,
        "archive",
        "archive/media/first.jpg",
    );
    assert!(resolve_archived_payload(&database, &missing_entry, &files).is_none());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn legacy_null_snapshot_is_not_reconstructed_from_current_settings() {
    let database = Database::open_in_memory().expect("database");
    let tweet_id = tweet_row(&database, "legacy-snapshot");
    let config = configured();
    let plan = plan_text_send(
        config.chat_id.clone(),
        None,
        "original text",
        format!("tweet-{tweet_id}:metadata"),
    )
    .to_outbox_entry(
        "bot-a",
        "Tweets/legacy-snapshot",
        Some(tweet_id),
        config.revision,
        1,
        0,
        "2026-10-01T00:00:00Z",
    )
    .expect("outbox plan");
    let id = database.enqueue_outbox(plan).expect("enqueue");
    database
            .execute_batch(&format!(
                "UPDATE telegram_outbox SET payload_schema_version = NULL, payload_json = NULL WHERE id = {id}"
            ))
            .expect("simulate legacy row");
    let entry = database
        .list_outbox_for_tweet("bot-a", tweet_id)
        .expect("outbox")
        .remove(0);
    assert!(entry_payload(&entry).is_none());
    assert!(restore_payload_from_entry(&entry).is_none());
}

#[test]
fn automatic_sending_requires_the_switch_and_a_target() {
    let mut config = configured();
    assert!(auto_send_enabled(&config));
    config.auto_send_on_archive = false;
    assert!(!auto_send_enabled(&config));
    config.auto_send_on_archive = true;
    config.chat_id = String::new();
    assert!(!auto_send_enabled(&config));
    config.chat_id = "-100777".to_owned();
    config.enabled = false;
    assert!(!auto_send_enabled(&config));
}

#[test]
fn a_pending_endpoint_migration_suspends_automatic_sending() {
    let mut config = configured();
    config.migration_pending = true;
    assert!(!auto_send_enabled(&config));
    // The pause survives re-enabling both switches; it is not a UI toggle.
    config.enabled = true;
    config.auto_send_on_archive = true;
    assert!(!auto_send_enabled(&config));
    config.migration_pending = false;
    assert!(auto_send_enabled(&config));
}

#[test]
fn queueing_an_archive_is_idempotent_and_ordered() {
    let database = Database::open_in_memory().expect("database");
    let tweet_id = tweet_row(&database, "queue");
    let config = configured();
    let media = vec![
        photo_plan("first", "sha-first"),
        photo_plan("second", "sha-second"),
    ];
    let intent = ArchiveSendIntent {
        tweet_row_id: tweet_id,
        archive_directory: "archive".to_owned(),
        metadata_text: Some("caption".to_owned()),
        media: media.clone(),
        plan_version: 1,
        bot_identity: "bot-a".to_owned(),
        chat_id: config.chat_id.clone(),
        message_thread_id: config.message_thread_id,
        config_revision: config.revision,
    };
    let ids = queue_archive_sends(&database, &intent, "2026-10-01T00:00:00Z").expect("queue");
    assert_eq!(ids.len(), 2, "one message plus one two-item album");

    let rows = database
        .list_outbox_for_tweet("bot-a", tweet_id)
        .expect("rows");
    let kinds: Vec<&str> = rows.iter().map(|row| row.message_kind.as_str()).collect();
    assert_eq!(kinds, ["message", "media_album"]);
    let orders: Vec<i64> = rows.iter().map(|row| row.plan_order).collect();
    assert_eq!(orders, [0, 1], "plan order is the send order");
    assert!(
        rows.iter().all(|row| row.config_version == config.revision),
        "the settings revision the entry was queued under is recorded"
    );

    // Re-queueing the same plan must not duplicate work.
    let repeated =
        queue_archive_sends(&database, &intent, "2026-10-01T00:05:00Z").expect("requeue");
    assert_eq!(repeated, ids, "the same rows are returned");
    assert_eq!(
        database
            .list_outbox_for_tweet("bot-a", tweet_id)
            .expect("rows")
            .len(),
        2
    );
}

#[test]
fn an_empty_plan_queues_nothing() {
    let database = Database::open_in_memory().expect("database");
    let tweet_id = tweet_row(&database, "empty");
    let intent = ArchiveSendIntent {
        tweet_row_id: tweet_id,
        archive_directory: "archive".to_owned(),
        metadata_text: Some("   ".to_owned()),
        media: Vec::new(),
        plan_version: 1,
        bot_identity: "bot-a".to_owned(),
        chat_id: "-100777".to_owned(),
        message_thread_id: None,
        config_revision: 1,
    };
    let ids = queue_archive_sends(&database, &intent, "2026-10-01T00:00:00Z").expect("queue");
    assert!(ids.is_empty());
    assert!(
        database
            .list_outbox_for_tweet("bot-a", tweet_id)
            .expect("rows")
            .is_empty()
    );
}
#[test]
fn archive_metadata_mapping_orders_media_and_rejects_unsafe_references() {
    let mut metadata = xarchive_core::ArchiveMetadata {
        schema_version: 1,
        tweet_id: "123".into(),
        url: "https://x.com/a/status/123".into(),
        tweet_type: "post".into(),
        author: xarchive_core::ArchiveAuthor {
            user_id: None,
            username: Some("a".into()),
            display_name: None,
        },
        created_at: None,
        text: "正文".into(),
        archived_at: "2026-10-04T00:00:00Z".into(),
        reply_to: None,
        quoted_tweet: None,
        media: vec![
            xarchive_core::ArchiveMedia {
                index: 1,
                media_id: None,
                media_type: "video".into(),
                file: "media/1.mp4".into(),
                mime_type: Some("video/mp4".into()),
                size_bytes: 4,
                sha256: "a".repeat(64),
            },
            xarchive_core::ArchiveMedia {
                index: 2,
                media_id: None,
                media_type: "photo".into(),
                file: "media/0.jpg".into(),
                mime_type: Some("image/jpeg".into()),
                size_bytes: 3,
                sha256: "b".repeat(64),
            },
        ],
    };
    let capture = |metadata: &xarchive_core::ArchiveMetadata| {
        ArchiveSendIntent::from_archive_metadata(
            1,
            "Tweets/123".into(),
            metadata,
            &configured(),
            "telegram-bot:42",
        )
    };
    let intent = capture(&metadata).unwrap();
    let record = intent
        .to_journal_record("archive-job", "2026-10-04T00:00:00Z")
        .unwrap();
    assert_eq!(record.state, "PREPARED");
    assert_eq!(record.bot_identity.as_deref(), Some("telegram-bot:42"));
    assert_eq!(record.plan_version, intent.plan_version);
    assert_eq!(
        serde_json::from_str::<Vec<PlannedMediaItem>>(&record.media_json).unwrap(),
        intent.media
    );
    assert!(
        intent
            .to_journal_record("", "2026-10-04T00:00:00Z")
            .is_err()
    );
    assert_eq!(
        intent.media[0].file_path,
        std::path::PathBuf::from("Tweets/123/media/1.mp4")
    );
    assert_eq!(intent.media[0].media_kind, MediaKind::Video);
    assert_eq!(
        intent.media[1].file_path,
        std::path::PathBuf::from("Tweets/123/media/0.jpg")
    );

    let windows_intent = ArchiveSendIntent::from_archive_metadata(
        1,
        r"Tweets\2126875744165056762".into(),
        &metadata,
        &configured(),
        "telegram-bot:42",
    )
    .expect("Windows backslash archive directory should normalize cleanly");
    assert_eq!(
        windows_intent.archive_directory,
        "Tweets/2126875744165056762"
    );
    assert!(
        ArchiveSendIntent::from_archive_metadata(
            1,
            r"..\escape".into(),
            &metadata,
            &configured(),
            "telegram-bot:42",
        )
        .is_err()
    );
    assert!(
        ArchiveSendIntent::from_archive_metadata(
            1,
            r"C:\Tweets\1".into(),
            &metadata,
            &configured(),
            "telegram-bot:42",
        )
        .is_err()
    );
    assert_eq!(intent.media[1].media_kind, MediaKind::Photo);
    assert!(
        xarchive_core::ArchiveMedia {
            index: 0,
            media_id: None,
            media_type: "photo".into(),
            file: "media/invalid.jpg".into(),
            mime_type: Some("image/jpeg".into()),
            size_bytes: 1,
            sha256: "c".repeat(64),
        }
        .validate()
        .is_err()
    );
    let mut original_config = configured();
    original_config.upload_mode = xarchive_telegram::UploadMode::OriginalFile;
    let original = ArchiveSendIntent::from_archive_metadata(
        1,
        "Tweets/123".into(),
        &metadata,
        &original_config,
        "telegram-bot:42",
    )
    .unwrap();
    assert!(
        original
            .media
            .iter()
            .all(|item| item.media_kind == MediaKind::Document)
    );
    assert!(intent.metadata_text.unwrap().contains("正文"));
    metadata.media[0].file = "../escape.mp4".into();
    assert!(capture(&metadata).is_err());
    metadata.media[0].file = "media/1.mp4".into();
}

#[test]
fn stopped_active_sender_never_reads_credentials_or_connects() {
    struct ForbiddenSecrets;
    impl xarchive_telegram::SecretStore for ForbiddenSecrets {
        fn get(&self, _: &str) -> Result<Option<String>, xarchive_telegram::SecretStoreError> {
            panic!("stopped sender must not read credentials");
        }
        fn set(&mut self, _: &str, _: &str) -> Result<(), xarchive_telegram::SecretStoreError> {
            panic!("sender must not write credentials");
        }
        fn delete(&mut self, _: &str) -> Result<(), xarchive_telegram::SecretStoreError> {
            panic!("sender must not delete credentials");
        }
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let mut worker = crate::telegram_worker::TelegramWorker::start_cooperative(
        Duration::from_secs(60),
        move |signal| {
            tx.send(signal.clone()).unwrap();
        },
    )
    .unwrap();
    worker.wake();
    let signal = rx.recv_timeout(Duration::from_secs(2)).unwrap();
    assert!(worker.stop_and_wait(Duration::from_secs(2)));
    let database = Database::open_in_memory().unwrap();
    let root = std::env::temp_dir().join(format!("tg-stopped-{}", std::process::id()));
    let files = FileStore::new(&root).unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let transport = ReqwestTelegramTransport::with_test_endpoint(format!(
        "http://{}",
        listener.local_addr().unwrap()
    ))
    .unwrap();
    let summary = block_on(run_active_archived_sends_cooperative(
        &database,
        &files,
        &transport,
        &ForbiddenSecrets,
        &configured(),
        Some(&signal),
        |_, _| panic!("stopped sender must not report progress"),
    ))
    .unwrap();
    assert_eq!(summary.claimed, 0);
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn active_sender_rejects_rotation_during_secret_retrieval() {
    struct RotatingSecrets<'a> {
        database: &'a Database,
        previous: i64,
    }
    impl xarchive_telegram::SecretStore for RotatingSecrets<'_> {
        fn get(&self, _: &str) -> Result<Option<String>, xarchive_telegram::SecretStoreError> {
            let replacement = self
                .database
                .prepare_telegram_credential_generation(
                    "telegram-bot:42",
                    "secret/replacement",
                    "t1",
                )
                .unwrap();
            self.database
                .activate_telegram_credential_generation(replacement, Some(self.previous))
                .unwrap();
            Ok(Some("123456:old-secret".into()))
        }
        fn set(&mut self, _: &str, _: &str) -> Result<(), xarchive_telegram::SecretStoreError> {
            panic!("read only");
        }
        fn delete(&mut self, _: &str) -> Result<(), xarchive_telegram::SecretStoreError> {
            panic!("read only");
        }
    }
    let database = Database::open_in_memory().unwrap();
    let previous = database
        .prepare_telegram_credential_generation("telegram-bot:42", "secret/old", "t0")
        .unwrap();
    database
        .activate_telegram_credential_generation(previous, None)
        .unwrap();
    let root = std::env::temp_dir().join(format!("tg-rotation-gate-{}", std::process::id()));
    let files = FileStore::new(&root).unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let transport = ReqwestTelegramTransport::with_test_endpoint(format!(
        "http://{}",
        listener.local_addr().unwrap()
    ))
    .unwrap();
    let error = block_on(run_active_archived_sends(
        &database,
        &files,
        &transport,
        &RotatingSecrets {
            database: &database,
            previous,
        },
        &configured(),
        |_, _| {},
    ))
    .expect_err("rotation must reject old secret");
    assert_eq!(
        error,
        "credential generation changed during secret retrieval"
    );
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn active_sender_disabled_and_missing_credential_never_access_secrets_or_network() {
    struct ForbiddenSecrets;
    impl xarchive_telegram::SecretStore for ForbiddenSecrets {
        fn get(&self, _: &str) -> Result<Option<String>, xarchive_telegram::SecretStoreError> {
            panic!("secret access forbidden before credential prerequisites");
        }
        fn set(&mut self, _: &str, _: &str) -> Result<(), xarchive_telegram::SecretStoreError> {
            panic!("sender cannot write secrets");
        }
        fn delete(&mut self, _: &str) -> Result<(), xarchive_telegram::SecretStoreError> {
            panic!("sender cannot delete secrets");
        }
    }
    let root = std::env::temp_dir().join(format!("tg-active-gate-{}", std::process::id()));
    let files = FileStore::new(&root).expect("files");
    let database = Database::open_in_memory().expect("database");
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("listener");
    listener.set_nonblocking(true).expect("nonblocking");
    let transport = ReqwestTelegramTransport::with_test_endpoint(format!(
        "http://{}",
        listener.local_addr().unwrap()
    ))
    .expect("transport");
    let mut config = configured();
    config.enabled = false;
    let result = block_on(run_active_archived_sends(
        &database,
        &files,
        &transport,
        &ForbiddenSecrets,
        &config,
        |_, _| {},
    ))
    .expect("disabled");
    assert_eq!(result.claimed, 0);
    config.enabled = true;
    config.migration_pending = true;
    let paused = block_on(run_active_archived_sends(
        &database,
        &files,
        &transport,
        &ForbiddenSecrets,
        &config,
        |_, _| {},
    ))
    .expect("paused");
    assert_eq!(paused.claimed, 0);
    config.migration_pending = false;
    let error = block_on(run_active_archived_sends(
        &database,
        &files,
        &transport,
        &ForbiddenSecrets,
        &config,
        |_, _| {},
    ))
    .expect_err("missing credential");
    assert_eq!(error, "active credential missing");
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    std::fs::remove_dir_all(root).expect("cleanup");
}

#[test]
fn a_due_message_is_sent_and_confirmed() {
    let database = Database::open_in_memory().expect("database");
    let tweet_id = tweet_row(&database, "queue");
    let config = configured();
    let intent = test_intent(&config, tweet_id, "archive", Some("caption"), Vec::new());
    let ids = queue_archive_sends(&database, &intent, "2026-10-01T00:00:00Z").expect("queue");
    let (address, server) = confirmed_server(r#"{"ok":true,"result":{"message_id":77}}"#);
    let transport = ReqwestTelegramTransport::with_test_endpoint(address).expect("transport");
    let payload = SendPayload::Message {
        chat_id: config.chat_id.clone(),
        message_thread_id: config.message_thread_id,
        text: "caption".to_owned(),
    };
    let summary = block_on(run_due_sends(
        &database,
        &transport,
        &BotToken::new("1234:TEST").expect("token"),
        &config,
        "bot-a",
        "2026-10-01T00:00:01Z",
        |entry| (entry.id == ids[0]).then(|| payload.clone()),
        |_, _| {},
    ))
    .expect("run");
    assert_eq!(summary.claimed, 1);
    assert_eq!(summary.sent, 1);

    let request = String::from_utf8_lossy(&server.join().expect("server")).to_ascii_lowercase();
    assert!(request.contains("sendmessage"), "{request}");
    assert!(request.contains("caption"), "{request}");

    let rows = database
        .list_outbox_for_tweet("bot-a", tweet_id)
        .expect("rows");
    assert_eq!(rows[0].state, OutboxState::Sent);
    assert_eq!(rows[0].telegram_message_id.as_deref(), Some("77"));
}

#[test]
fn a_claimed_row_reports_terminal_progress_stages_only() {
    let database = Database::open_in_memory().expect("database");
    let tweet_id = tweet_row(&database, "progress");
    let config = configured();
    let intent = test_intent(&config, tweet_id, "archive", Some("caption"), Vec::new());
    queue_archive_sends(&database, &intent, "2026-10-01T00:00:00Z").expect("queue");
    let (address, server) = confirmed_server(r#"{"ok":true,"result":{"message_id":78}}"#);
    let transport = ReqwestTelegramTransport::with_test_endpoint(address).expect("transport");
    let payload = SendPayload::Message {
        chat_id: config.chat_id.clone(),
        message_thread_id: config.message_thread_id,
        text: "caption".to_owned(),
    };
    let reported = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let sink = std::rc::Rc::clone(&reported);
    block_on(run_due_sends(
        &database,
        &transport,
        &BotToken::new("1234:TEST").expect("token"),
        &config,
        "bot-a",
        "2026-10-01T00:00:01Z",
        |_| Some(payload.clone()),
        move |key, stage| sink.borrow_mut().push((key.to_owned(), stage)),
    ))
    .expect("run");
    let _ = server.join().expect("server");
    let stages = reported.borrow();
    assert!(!stages.is_empty(), "no progress stage was reported");
    // Every stage belongs to the claimed archive unit and ends confirmed.
    assert!(stages.iter().all(|(key, _)| !key.is_empty()));
    assert!(
        matches!(stages.last().expect("stage").1, UploadStage::Confirmed),
        "{stages:?}"
    );
    // A text unit has no byte stream, so it must not invent upload progress.
    assert!(
        !stages
            .iter()
            .any(|(_, stage)| matches!(stage, UploadStage::Uploading { .. })),
        "{stages:?}"
    );
    // A text unit reports queued, awaiting and confirmed in order.
    let reported: Vec<&str> = stages
        .iter()
        .map(|(_, stage)| match stage {
            UploadStage::Queued => "queued",
            UploadStage::AwaitingResult => "awaiting",
            UploadStage::Confirmed => "confirmed",
            UploadStage::CheckingFile => "checking",
            UploadStage::Uploading { .. } => "uploading",
        })
        .collect();
    assert_eq!(reported, vec!["queued", "awaiting", "confirmed"]);
}

#[test]
fn text_payload_sends_to_its_persisted_topic() {
    let database = Database::open_in_memory().expect("database");
    let tweet_id = tweet_row(&database, "topic-text");
    let config = configured();
    let intent = topic_intent(&config, tweet_id, Vec::new());
    let ids = queue_archive_sends(&database, &intent, "2026-10-01T00:00:00Z")
        .expect("queue topic message");
    let (address, server) = confirmed_server(r#"{"ok":true,"result":{"message_id":78}}"#);
    let transport = ReqwestTelegramTransport::with_test_endpoint(address).expect("transport");
    let payload = SendPayload::Message {
        chat_id: config.chat_id.clone(),
        message_thread_id: Some(42),
        text: "topic message".to_owned(),
    };

    let summary = block_on(run_due_sends(
        &database,
        &transport,
        &BotToken::new("1234:TEST").expect("token"),
        &config,
        "bot-a",
        "2026-10-01T00:00:01Z",
        |entry| (entry.id == ids[0]).then(|| payload.clone()),
        |_, _| {},
    ))
    .expect("send");
    assert_eq!(summary.sent, 1);

    let request = String::from_utf8_lossy(&server.join().expect("server")).to_ascii_lowercase();
    assert!(request.contains("message_thread_id"), "{request}");
    assert!(request.contains("42"), "{request}");
}

#[test]
fn an_unknown_entry_is_never_claimed_automatically() {
    let database = Database::open_in_memory().expect("database");
    let tweet_id = tweet_row(&database, "queue");
    let config = configured();
    let intent = test_intent(&config, tweet_id, "archive", Some("caption"), Vec::new());
    let ids = queue_archive_sends(&database, &intent, "2026-10-01T00:00:00Z").expect("queue");

    // A worker claimed the entry, started the request, then died.
    let metadata_key = format!("tweet-{tweet_id}:metadata");
    let claimed = database
        .claim_outbox(
            "bot-a",
            &metadata_key,
            "claim-1",
            "2026-10-01T00:00:01Z",
            "2026-10-01T00:05:01Z",
        )
        .expect("claim");
    assert!(
        claimed.is_some(),
        "the deliberate re-send path can claim it"
    );
    database
        .mark_request_started("claim-1", "2026-10-01T00:00:02Z")
        .expect("started");

    let recovered = recover_expired_claims(&database, "2026-10-01T00:10:00Z").expect("recovered");
    assert_eq!(recovered, 1);
    let rows = database
        .list_outbox_for_tweet("bot-a", tweet_id)
        .expect("rows");
    assert_eq!(rows[0].state, OutboxState::Unknown);

    // The automatic run must not touch it, even when it is due.
    let (address, _server) = confirmed_server(r#"{"ok":true,"result":{"message_id":5}}"#);
    let transport = ReqwestTelegramTransport::with_test_endpoint(address).expect("transport");
    let summary = block_on(run_due_sends(
        &database,
        &transport,
        &BotToken::new("1234:TEST").expect("token"),
        &config,
        "bot-a",
        "2026-10-01T00:10:00Z",
        |_| None,
        |_, _| {},
    ))
    .expect("run");
    assert_eq!(summary.claimed, 0, "UNKNOWN waits for a human decision");
    let rows = database
        .list_outbox_for_tweet("bot-a", tweet_id)
        .expect("rows");
    assert_eq!(rows[0].state, OutboxState::Unknown);
    assert_eq!(rows[0].id, ids[0]);
}

#[test]
fn a_claim_that_expired_before_the_request_retries_instead() {
    let database = Database::open_in_memory().expect("database");
    let tweet_id = tweet_row(&database, "crash");
    let config = configured();
    let intent = test_intent(&config, tweet_id, "archive", Some("caption"), Vec::new());
    queue_archive_sends(&database, &intent, "2026-10-01T00:00:00Z").expect("queue");
    let metadata_key = format!("tweet-{tweet_id}:metadata");
    database
        .claim_outbox(
            "bot-a",
            &metadata_key,
            "claim-1",
            "2026-10-01T00:00:01Z",
            "2026-10-01T00:05:01Z",
        )
        .expect("claim");
    let recovered = recover_expired_claims(&database, "2026-10-01T00:10:00Z").expect("recovered");
    assert_eq!(recovered, 1);
    let rows = database
        .list_outbox_for_tweet("bot-a", tweet_id)
        .expect("rows");
    assert_eq!(
        rows[0].state,
        OutboxState::RetryWait,
        "nothing was sent, so the entry stays retryable"
    );
}
#[test]
fn confirmed_cache_remains_scoped_to_original_bot_after_rotation() {
    let database = Database::open_in_memory().unwrap();
    let original = "telegram-bot:42";
    let replacement = "telegram-bot:43";
    let old = database
        .prepare_telegram_credential_generation(original, "secret/cache-old", "t0")
        .unwrap();
    database
        .activate_telegram_credential_generation(old, None)
        .unwrap();
    let new = database
        .prepare_telegram_credential_generation(replacement, "secret/cache-new", "t1")
        .unwrap();
    database
        .activate_telegram_credential_generation(new, Some(old))
        .unwrap();
    let item = photo_plan("rotation-cache", "sha-rotation-cache");
    let payload = SendPayload::Media {
        chat_id: "-100".into(),
        message_thread_id: None,
        items: vec![item.clone()],
    };
    let success = SendAttemptSuccess {
        telegram_message_id: "77".into(),
        results_json: Some(r#"{"file_ids":["original-file"]}"#.into()),
    };
    store_confirmed_files(&database, original, &payload, &success, "t2").unwrap();
    assert_eq!(
        cached_file_id(&database, original, &item)
            .unwrap()
            .map(|value| value.file_id),
        Some("original-file".into())
    );
    assert_eq!(cached_file_id(&database, replacement, &item).unwrap(), None);
}

#[test]
fn a_cached_photo_is_sent_by_identifier_without_a_body() {
    let database = Database::open_in_memory().expect("database");
    let tweet_id = tweet_row(&database, "queue");
    let config = configured();
    let item = photo_plan("cached", "sha-cached");
    let intent = test_intent(&config, tweet_id, "archive", None, vec![item.clone()]);
    let ids = queue_archive_sends(&database, &intent, "2026-10-01T00:00:00Z").expect("queue");
    database
        .store_file_id(
            &cache_key("bot-a", &item).expect("cache key"),
            &CachedFileId {
                file_id: "cached-photo-id".to_owned(),
                file_unique_id: "unique-1".to_owned(),
                file_size: 9,
                confirmed_at: "2026-10-01T00:00:00Z".to_owned(),
            },
        )
        .expect("cached");

    let (address, server) = confirmed_server(
        r#"{"ok":true,"result":{"message_id":31,"photo":{"file_id":"cached-photo-id"}}}"#,
    );
    let transport = ReqwestTelegramTransport::with_test_endpoint(address).expect("transport");
    let payload = SendPayload::Media {
        chat_id: config.chat_id.clone(),
        message_thread_id: config.message_thread_id,
        items: vec![item],
    };
    let summary = block_on(run_due_sends(
        &database,
        &transport,
        &BotToken::new("1234:TEST").expect("token"),
        &config,
        "bot-a",
        "2026-10-01T00:00:01Z",
        |entry| (entry.id == ids[0]).then(|| payload.clone()),
        |_, _| {},
    ))
    .expect("run");
    assert_eq!(summary.sent, 1);

    let request = String::from_utf8_lossy(&server.join().expect("server")).to_ascii_lowercase();
    assert!(request.contains("sendphoto"), "{request}");
    assert!(
        request.contains("cached-photo-id"),
        "the cached identifier was sent: {request}"
    );
    assert!(
        !request.contains("multipart/form-data"),
        "a cached identifier needs no upload body: {request}"
    );
    let rows = database
        .list_outbox_for_tweet("bot-a", tweet_id)
        .expect("rows");
    assert_eq!(rows[0].state, OutboxState::Sent);
    assert_eq!(rows[0].telegram_message_id.as_deref(), Some("31"));
}

#[test]
fn a_cached_document_is_reused_without_upload_and_isolated_from_photo() {
    let database = Database::open_in_memory().expect("database");
    let tweet_id = tweet_row(&database, "doc-cache");
    let config = configured();
    let mut doc_item = photo_plan("doc-1", "sha-shared-content");
    doc_item.media_kind = MediaKind::Document;
    let photo_item = photo_plan("photo-1", "sha-shared-content");

    // 1. Cache miss -> upload -> extract document.file_id and store in file_cache.
    let doc_key = cache_key("bot-a", &doc_item).expect("doc cache key");
    let photo_key = cache_key("bot-a", &photo_item).expect("photo cache key");
    assert_ne!(
        doc_key, photo_key,
        "Photo and Document keys must stay isolated"
    );

    let doc_payload = SendPayload::Media {
        chat_id: config.chat_id.clone(),
        message_thread_id: config.message_thread_id,
        items: vec![doc_item.clone()],
    };
    let success = SendAttemptSuccess {
        telegram_message_id: "41".into(),
        results_json: Some(r#"{"file_ids":["cached-doc-id"]}"#.into()),
    };
    store_confirmed_files(
        &database,
        "bot-a",
        &doc_payload,
        &success,
        "2026-10-01T00:00:00Z",
    )
    .expect("store document file_id");
    assert_eq!(
        cached_file_id(&database, "bot-a", &doc_item)
            .expect("lookup doc")
            .map(|entry| entry.file_id),
        Some("cached-doc-id".to_owned())
    );
    assert_eq!(
        cached_file_id(&database, "bot-a", &photo_item).expect("lookup photo"),
        None,
        "storing a Document file_id must not populate Photo cache"
    );

    // 2. Second send hits cache and calls sendDocument without multipart/form-data.
    let intent = test_intent(&config, tweet_id, "archive", None, vec![doc_item.clone()]);
    let ids = queue_archive_sends(&database, &intent, "2026-10-01T00:00:01Z").expect("queue");
    let (address, server) = confirmed_server(
        r#"{"ok":true,"result":{"message_id":42,"document":{"file_id":"cached-doc-id"}}}"#,
    );
    let transport = ReqwestTelegramTransport::with_test_endpoint(address).expect("transport");
    let summary = block_on(run_due_sends(
        &database,
        &transport,
        &BotToken::new("1234:TEST").expect("token"),
        &config,
        "bot-a",
        "2026-10-01T00:00:02Z",
        |entry| (entry.id == ids[0]).then(|| doc_payload.clone()),
        |_, _| {},
    ))
    .expect("run");
    assert_eq!(summary.sent, 1);

    let request = String::from_utf8_lossy(&server.join().expect("server")).to_ascii_lowercase();
    assert!(request.contains("senddocument"), "{request}");
    assert!(request.contains("cached-doc-id"), "{request}");
    assert!(
        !request.contains("multipart/form-data"),
        "a cached document identifier needs no upload body: {request}"
    );
}

#[test]
fn a_media_plan_without_a_resolvable_payload_needs_a_new_plan() {
    let database = Database::open_in_memory().expect("database");
    let tweet_id = tweet_row(&database, "queue");
    let config = configured();
    let intent = test_intent(
        &config,
        tweet_id,
        "archive",
        None,
        vec![photo_plan("gone", "sha-gone")],
    );
    let ids = queue_archive_sends(&database, &intent, "2026-10-01T00:00:00Z").expect("queue");
    let (address, _server) = confirmed_server(r#"{"ok":true,"result":{"message_id":9}}"#);
    let transport = ReqwestTelegramTransport::with_test_endpoint(address).expect("transport");
    let summary = block_on(run_due_sends(
        &database,
        &transport,
        &BotToken::new("1234:TEST").expect("token"),
        &config,
        "bot-a",
        "2026-10-01T00:00:01Z",
        |_| None,
        |_, _| {},
    ))
    .expect("run");
    assert_eq!(summary.failed, 1, "a missing payload is a plan problem");
    let rows = database
        .list_outbox_for_tweet("bot-a", tweet_id)
        .expect("rows");
    assert_eq!(rows[0].id, ids[0]);
    assert_eq!(rows[0].state, OutboxState::FailedPermanent);
    assert!(
        rows[0]
            .last_error_message
            .as_deref()
            .is_some_and(|message| message.contains("no longer available")),
        "the reason is recorded: {:?}",
        rows[0].last_error_message
    );
}

#[test]
fn auto_archive_intent_and_manual_backfill_include_created_at_in_metadata_text() {
    let metadata = xarchive_core::ArchiveMetadata {
        schema_version: 1,
        tweet_id: "987654321".into(),
        url: "https://x.com/alice/status/987654321".into(),
        tweet_type: "post".into(),
        author: xarchive_core::ArchiveAuthor {
            user_id: None,
            username: Some("alice".into()),
            display_name: Some("Alice".into()),
        },
        created_at: Some("2026-12-15T12:34:56Z".into()),
        text: "自动归档正文".into(),
        archived_at: "2026-12-15T12:40:00Z".into(),
        reply_to: None,
        quoted_tweet: None,
        media: vec![xarchive_core::ArchiveMedia {
            index: 1,
            media_id: None,
            media_type: "photo".into(),
            file: "media/0.jpg".into(),
            mime_type: Some("image/jpeg".into()),
            size_bytes: 3,
            sha256: "b".repeat(64),
        }],
    };
    let intent = ArchiveSendIntent::from_archive_metadata(
        1,
        "Tweets/987654321".into(),
        &metadata,
        &configured(),
        "telegram-bot:42",
    )
    .expect("auto intent");
    let intent_text = intent.metadata_text.as_deref().expect("metadata text");
    assert!(
        intent_text.contains("发布时间：2026-12-15 12:34 UTC"),
        "auto intent should contain formatted created_at: {intent_text}"
    );
    let entries = archive_plan_entries(&intent, "2026-12-15T12:40:01Z").expect("plan entries");
    assert_eq!(entries.len(), 1, "short metadata merges into photo caption");
    assert!(
        entries[0]
            .payload_json
            .contains("发布时间：2026-12-15 12:34 UTC"),
        "merged caption payload should contain created_at: {}",
        entries[0].payload_json
    );

    let root = std::env::temp_dir().join(format!("tg-manual-created-at-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let database = Database::open_in_memory().expect("database");
    let generation = database
        .prepare_telegram_credential_generation(
            "telegram-bot:42",
            "secret/ref",
            "2026-12-15T12:00:00Z",
        )
        .expect("prepare credential");
    database
        .activate_telegram_credential_with_resume(
            generation,
            None,
            "automatic",
            "2026-12-15T12:00:01Z",
        )
        .expect("activate credential");

    // Case 1: manual backfill reads created_at from tweet.json.
    let tweet_json_row = database
        .insert_tweet(
            "111111",
            "https://x.com/alice/status/111111",
            "post",
            "archived",
            "2026-12-15T12:40:00Z",
        )
        .expect("tweet 1");
    let dir_one = "Tweets/alice/111111";
    std::fs::create_dir_all(root.join(dir_one)).expect("dir 1");
    let meta_one = xarchive_core::ArchiveMetadata {
        schema_version: 1,
        tweet_id: "111111".into(),
        url: "https://x.com/alice/status/111111".into(),
        tweet_type: "post".into(),
        author: xarchive_core::ArchiveAuthor {
            user_id: None,
            username: Some("alice".into()),
            display_name: Some("Alice".into()),
        },
        created_at: Some("2026-12-15T12:34:56Z".into()),
        text: "来自 tweet.json".into(),
        archived_at: "2026-12-15T12:40:00Z".into(),
        reply_to: None,
        quoted_tweet: None,
        media: Vec::new(),
    };
    std::fs::write(
        root.join(dir_one).join("tweet.json"),
        serde_json::to_string(&meta_one).expect("serialize meta_one"),
    )
    .expect("write tweet.json");
    database
        .update_tweet_metadata(tweet_json_row, &meta_one, dir_one)
        .expect("update meta 1");

    // Case 2: manual backfill falls back to tweets.created_at when tweet.json is absent.
    let db_fallback_row = database
        .insert_tweet(
            "222222",
            "https://x.com/bob/status/222222",
            "post",
            "archived",
            "2026-12-15T12:41:00Z",
        )
        .expect("tweet 2");
    let dir_two = "Tweets/bob/222222";
    let meta_two = xarchive_core::ArchiveMetadata {
        schema_version: 1,
        tweet_id: "222222".into(),
        url: "https://x.com/bob/status/222222".into(),
        tweet_type: "post".into(),
        author: xarchive_core::ArchiveAuthor {
            user_id: None,
            username: Some("bob".into()),
            display_name: Some("Bob".into()),
        },
        created_at: Some("2026-12-15T20:34:56+08:00".into()),
        text: "来自数据库回退".into(),
        archived_at: "2026-12-15T12:41:00Z".into(),
        reply_to: None,
        quoted_tweet: None,
        media: Vec::new(),
    };
    database
        .update_tweet_metadata(db_fallback_row, &meta_two, dir_two)
        .expect("update meta 2");

    // Case 3: tweet.json exists with created_at = null, falling back to tweets.created_at.
    let partial_json_row = database
        .insert_tweet(
            "333333",
            "https://x.com/carol/status/333333",
            "post",
            "archived",
            "2026-12-15T12:42:00Z",
        )
        .expect("tweet 3");
    let dir_three = "Tweets/carol/333333";
    std::fs::create_dir_all(root.join(dir_three)).expect("dir 3");
    let meta_three_db = xarchive_core::ArchiveMetadata {
        schema_version: 1,
        tweet_id: "333333".into(),
        url: "https://x.com/carol/status/333333".into(),
        tweet_type: "post".into(),
        author: xarchive_core::ArchiveAuthor {
            user_id: None,
            username: Some("carol".into()),
            display_name: Some("Carol".into()),
        },
        created_at: Some("2026-12-15T07:34:56-05:00".into()),
        text: "tweet.json 缺 created_at 时回退 DB".into(),
        archived_at: "2026-12-15T12:42:00Z".into(),
        reply_to: None,
        quoted_tweet: None,
        media: Vec::new(),
    };
    let mut meta_three_file = meta_three_db.clone();
    meta_three_file.created_at = None;
    std::fs::write(
        root.join(dir_three).join("tweet.json"),
        serde_json::to_string(&meta_three_file).expect("serialize meta_three"),
    )
    .expect("write partial tweet.json");
    database
        .update_tweet_metadata(partial_json_row, &meta_three_db, dir_three)
        .expect("update meta 3");

    let enqueue_result = crate::commands::telegram::enqueue_manual_tweet_ids_into_outbox(
        &database,
        &root,
        &configured(),
        &[
            "111111".to_owned(),
            "222222".to_owned(),
            "333333".to_owned(),
        ],
        "2026-12-15T12:45:00Z",
    )
    .expect("manual enqueue");
    assert_eq!(enqueue_result.queued, 3);
    assert_eq!(enqueue_result.failed, 0);

    let rows_one = database
        .list_outbox_for_tweet("telegram-bot:42", tweet_json_row)
        .expect("outbox 1");
    assert_eq!(rows_one.len(), 1);
    assert!(
        rows_one[0]
            .payload_json
            .as_deref()
            .is_some_and(|payload| payload.contains("发布时间：2026-12-15 12:34 UTC")),
        "manual enqueue from tweet.json should include created_at: {:?}",
        rows_one[0].payload_json
    );

    let rows_two = database
        .list_outbox_for_tweet("telegram-bot:42", db_fallback_row)
        .expect("outbox 2");
    assert_eq!(rows_two.len(), 1);
    assert!(
        rows_two[0]
            .payload_json
            .as_deref()
            .is_some_and(|payload| payload.contains("发布时间：2026-12-15 20:34 UTC+08:00")),
        "manual enqueue fallback from DB should include created_at: {:?}",
        rows_two[0].payload_json
    );

    let rows_three = database
        .list_outbox_for_tweet("telegram-bot:42", partial_json_row)
        .expect("outbox 3");
    assert_eq!(rows_three.len(), 1);
    assert!(
        rows_three[0]
            .payload_json
            .as_deref()
            .is_some_and(|payload| payload.contains("发布时间：2026-12-15 07:34 UTC-05:00")),
        "manual enqueue should fall back to DB created_at when tweet.json lacks it: {:?}",
        rows_three[0].payload_json
    );
    let _ = std::fs::remove_dir_all(&root);
}
