//! The bounded claim loop that executes queued sends.
//!
//! Split out of `telegram_send.rs` without changing behaviour or the public
//! path: the parent re-exports these items, so `crate::telegram_send::<name>`
//! keeps resolving.
//!
//! Invariants that must not move:
//!
//! * one run claims at most `MAX_SENDS_PER_RUN` entries, so a large backlog
//!   cannot starve the application;
//! * every durable boundary re-reads the clock instead of reusing one reading;
//! * a claim is renewed before completion is polled, and a lost renewal aborts
//!   the attempt instead of letting it finish unowned;
//! * a stopped worker claims nothing and reads no secret;
//! * the credential generation is re-checked after the secret is fetched, so a
//!   rotation cannot send with a token that is no longer active.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use xarchive_storage::{Database, FileStore};

use xarchive_telegram::{
    BotToken, OutboxEntry, ReqwestTelegramTransport, RunAttemptError, SendFailure, SendPayload,
    TelegramOutboxStore, UploadStage,
};

use crate::clock;
use crate::config::TelegramConfig;

use super::delivery::{evict_rejected_files, execute_payload, store_confirmed_files};
use super::ledger_bridge::{
    IdempotentPayloadAction, prepare_idempotent_payload, record_confirmed_tg_deliveries,
};
use super::{reconcile_archived_send_intents, recover_expired_claims, resolve_archived_payload};

/// Bounded batch: one run must not starve the application when a large backlog
/// exists. The next scheduled run continues where this one stopped.
const MAX_SENDS_PER_RUN: usize = 10;

/// Claim lease: long enough for a slow upload, short enough that a crashed
/// worker's entry becomes recoverable without manual action.
const CLAIM_LEASE: Duration = Duration::from_secs(300);

/// What one queue run did, for logs and task events.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SendRunSummary {
    pub claimed: u32,
    pub sent: u32,
    /// A retry was scheduled (`RETRY_WAIT`).
    pub deferred: u32,
    /// The outcome is unknown and waits for review.
    pub unknown: u32,
    /// A permanent failure or one that needs a corrected plan.
    pub failed: u32,
}

/// Execute the due queue once.
///
/// Persisted version-1 snapshots are authoritative; media references are
/// resolved by `resolve`. Historical NULL snapshots are not reconstructed.
/// `None` means the archive no longer has the payload and is recorded as a
/// plan needing correction instead of being silently skipped. `on_progress` receives each entry's
/// upload stages. A run stops after [`MAX_SENDS_PER_RUN`] entries or when
/// nothing is due; `UNKNOWN` entries are never picked up automatically.
///
/// The parameters stay separate rather than bundled into a context struct: the
/// sender needs the store, the transport, the settings and the clock reading
/// independently, and a wrapper would only rename them.
#[allow(clippy::too_many_arguments)]
pub async fn run_due_sends<R, P>(
    database: &Database,
    transport: &ReqwestTelegramTransport,
    token: &BotToken,
    config: &TelegramConfig,
    bot_identity: &str,
    now: &str,
    resolve: R,
    on_progress: P,
) -> Result<SendRunSummary, String>
where
    R: Fn(&OutboxEntry) -> Option<SendPayload>,
    P: FnMut(&str, UploadStage),
{
    run_due_sends_with_clock(
        database,
        transport,
        token,
        config,
        bot_identity,
        || now.to_owned(),
        resolve,
        on_progress,
    )
    .await
}

/// Queue runner with a fresh time reading at every durable boundary.
#[allow(clippy::too_many_arguments)]
pub async fn run_due_sends_with_clock<R, P, C>(
    database: &Database,
    transport: &ReqwestTelegramTransport,
    token: &BotToken,
    config: &TelegramConfig,
    bot_identity: &str,
    current_time: C,
    resolve: R,
    on_progress: P,
) -> Result<SendRunSummary, String>
where
    R: Fn(&OutboxEntry) -> Option<SendPayload>,
    P: FnMut(&str, UploadStage),
    C: Fn() -> String,
{
    run_due_sends_with_generation(
        database,
        transport,
        token,
        config,
        bot_identity,
        None,
        None,
        None,
        current_time,
        resolve,
        on_progress,
    )
    .await
}

fn purge_confirmed_tweet_local_media(
    database: &Database,
    archive_root: &std::path::Path,
    bot_identity: &str,
    chat_id: &str,
    tweet_row_id: i64,
    purged_at: &str,
) {
    let Ok(true) =
        database.all_outbox_entries_confirmed_for_tweet(bot_identity, chat_id, tweet_row_id)
    else {
        return;
    };
    let Ok((archive_dir, media_rel_paths)) = database.list_media_paths_for_tweet_row(tweet_row_id)
    else {
        return;
    };
    let Ok(canonical_root) = std::fs::canonicalize(archive_root) else {
        return;
    };
    for rel_path in &media_rel_paths {
        let rel = std::path::Path::new(rel_path.trim());
        if rel.as_os_str().is_empty()
            || rel.is_absolute()
            || rel.components().any(|c| {
                matches!(
                    c,
                    std::path::Component::ParentDir
                        | std::path::Component::RootDir
                        | std::path::Component::Prefix(_)
                )
            })
        {
            continue;
        }
        let candidate = archive_root.join(rel);
        if !candidate.exists() {
            continue;
        }
        if let Ok(canonical_file) = std::fs::canonicalize(&candidate)
            && canonical_file.starts_with(&canonical_root)
            && canonical_file.is_file()
        {
            let _ = std::fs::remove_file(&canonical_file);
        }
    }
    if let Some(dir_str) = archive_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let rel_dir = std::path::Path::new(dir_str);
        if !rel_dir.is_absolute()
            && !rel_dir.components().any(|c| {
                matches!(
                    c,
                    std::path::Component::ParentDir
                        | std::path::Component::RootDir
                        | std::path::Component::Prefix(_)
                )
            })
            && let Ok(mut current) = std::fs::canonicalize(archive_root.join(rel_dir))
        {
            while current.starts_with(&canonical_root) && current != canonical_root {
                if std::fs::remove_dir(&current).is_err() {
                    break;
                }
                let Some(parent) = current.parent() else {
                    break;
                };
                current = parent.to_path_buf();
            }
        }
    }
    let _ = database.mark_tweet_local_media_purged(tweet_row_id, purged_at);
}

#[allow(clippy::too_many_arguments)]
async fn run_due_sends_with_generation<R, P, C>(
    database: &Database,
    transport: &ReqwestTelegramTransport,
    token: &BotToken,
    config: &TelegramConfig,
    bot_identity: &str,
    generation: Option<i64>,
    stop: Option<&crate::telegram_worker::WorkerStopSignal>,
    archive_root: Option<&std::path::Path>,
    current_time: C,
    resolve: R,
    mut on_progress: P,
) -> Result<SendRunSummary, String>
where
    R: Fn(&OutboxEntry) -> Option<SendPayload>,
    P: FnMut(&str, UploadStage),
    C: Fn() -> String,
{
    let mut summary = SendRunSummary::default();
    while (summary.claimed as usize) < MAX_SENDS_PER_RUN {
        if stop.is_some_and(|signal| signal.is_stopping()) {
            break;
        }
        let captured_time = current_time();
        let now = captured_time.as_str();
        let claim_token = claim_token(bot_identity, summary.claimed);
        let lease_until = clock::timestamp_after(now, CLAIM_LEASE);
        let claimed = match generation {
            Some(generation) => database.claim_due_outbox_for_generation(
                generation,
                bot_identity,
                &claim_token,
                now,
                &lease_until,
            ),
            None => database.claim_due_outbox(bot_identity, &claim_token, now, &lease_until),
        };
        let Some(entry) = claimed.map_err(|error| error.to_string())? else {
            break;
        };
        summary.claimed += 1;
        let key = entry.idempotency_key.clone();
        let attempt = entry.attempt_count.saturating_sub(1);
        let raw_payload = if entry.payload_schema_version.is_some() {
            entry_payload(&entry)
        } else {
            None
        };
        let resolved_payload = raw_payload.as_ref().and_then(|payload| match payload {
            SendPayload::Media { .. } => resolve(&entry),
            payload => Some(payload.clone()),
        });

        let (payload, matched_asset_ids, group_chunk_index) = match prepare_idempotent_payload(
            database,
            &entry,
            raw_payload.as_ref(),
            resolved_payload,
        ) {
            IdempotentPayloadAction::AlreadyDelivered {
                existing_message_id,
            } => {
                let confirmed_at = current_time();
                database
                    .record_outbox_sent(&claim_token, &existing_message_id, None, &confirmed_at)
                    .map_err(|error| error.to_string())?;
                on_progress(&key, UploadStage::Confirmed);
                summary.sent += 1;
                continue;
            }
            IdempotentPayloadAction::Send {
                payload,
                matched_asset_ids,
                group_chunk_index,
            } => (payload, matched_asset_ids, group_chunk_index),
        };

        // The transport progress callback must be `Send + 'static`, so stages
        // are collected per entry and replayed to the caller afterwards.
        let stages: Arc<Mutex<Vec<UploadStage>>> = Arc::new(Mutex::new(Vec::new()));
        let collected = Arc::clone(&stages);
        let execution = execute_payload(
            database,
            transport,
            token,
            config,
            bot_identity,
            payload.clone(),
            collected,
        );
        let attempt_future = xarchive_telegram::run_claimed_attempt_with_clock(
            database,
            &claim_token,
            attempt,
            &current_time,
            |delay| clock::timestamp_after(&current_time(), delay),
            execution,
        );
        let guarded = with_claim_heartbeat(database, &claim_token, &current_time, attempt_future);
        tokio::pin!(guarded);
        let mut progress_tick = tokio::time::interval(Duration::from_millis(100));
        let outcome = loop {
            tokio::select! {
                result = &mut guarded => break result,
                _ = progress_tick.tick() => {
                    for stage in std::mem::take(&mut *stages.lock().expect("stages")) {
                        on_progress(&key, stage);
                    }
                }
            }
        };
        for stage in std::mem::take(&mut *stages.lock().expect("stages")) {
            on_progress(&key, stage);
        }

        match outcome {
            Ok(success) => {
                summary.sent += 1;
                let confirmed_at = current_time();
                // Confirmed results are the only thing that may populate the cache.
                if let Some(payload) = payload {
                    store_confirmed_files(
                        database,
                        bot_identity,
                        &payload,
                        &success,
                        &confirmed_at,
                    )?;
                    record_confirmed_tg_deliveries(
                        database,
                        &entry,
                        raw_payload.as_ref(),
                        &payload,
                        &matched_asset_ids,
                        group_chunk_index,
                        &success,
                        &confirmed_at,
                    )?;
                }
                // Safety invariant: only purge local media after durable SENT
                // confirmation with a non-empty telegram_message_id and archive
                // root containment verification.
                if config.delete_local_files_after_confirmed
                    && !success.telegram_message_id.trim().is_empty()
                    && let (Some(root), Some(tweet_row_id)) = (archive_root, entry.tweet_id)
                {
                    purge_confirmed_tweet_local_media(
                        database,
                        root,
                        bot_identity,
                        &entry.chat_id,
                        tweet_row_id,
                        &confirmed_at,
                    );
                }
            }
            Err(RunAttemptError::Failed { classification, .. }) => match classification {
                SendFailure::Unknown => summary.unknown += 1,
                SendFailure::Permanent => summary.failed += 1,
                SendFailure::MediaCorrection => {
                    summary.failed += 1;
                    // Only an explicit "identifier is dead" answer may evict the
                    // cache entry; every other failure keeps it.
                    if let Some(payload) = payload {
                        evict_rejected_files(database, bot_identity, &payload)?;
                    }
                }
                _ => summary.deferred += 1,
            },
            Err(RunAttemptError::StaleClaim) => {
                // Another worker owns the row; its outcome is authoritative.
                summary.deferred += 1;
            }
            Err(RunAttemptError::Store(error)) => return Err(error.to_string()),
        }
    }
    Ok(summary)
}

pub(in crate::telegram_send) async fn with_claim_heartbeat<F, C>(
    database: &Database,
    claim: &str,
    clock: &C,
    attempt: F,
) -> Result<xarchive_telegram::SendAttemptSuccess, RunAttemptError>
where
    F: std::future::Future<Output = Result<xarchive_telegram::SendAttemptSuccess, RunAttemptError>>,
    C: Fn() -> String,
{
    with_claim_heartbeat_interval(database, claim, clock, attempt, Duration::from_secs(60)).await
}

pub(in crate::telegram_send) async fn with_claim_heartbeat_interval<F, C>(
    database: &Database,
    claim: &str,
    clock: &C,
    attempt: F,
    interval: Duration,
) -> Result<xarchive_telegram::SendAttemptSuccess, RunAttemptError>
where
    F: std::future::Future<Output = Result<xarchive_telegram::SendAttemptSuccess, RunAttemptError>>,
    C: Fn() -> String,
{
    let mut attempt = std::pin::pin!(attempt);
    let mut heartbeat = Box::pin(tokio::time::sleep(interval));
    std::future::poll_fn(|context| {
        use std::future::Future;
        // Renew before polling completion when both become ready together.
        if heartbeat.as_mut().poll(context).is_ready() {
            let now = clock();
            let deadline = clock::timestamp_after(&now, CLAIM_LEASE);
            match database.renew_outbox_claim(claim, &deadline, &now) {
                Ok(true) => heartbeat
                    .as_mut()
                    .reset(tokio::time::Instant::now() + interval),
                Ok(false) => return std::task::Poll::Ready(Err(RunAttemptError::StaleClaim)),
                Err(error) => return std::task::Poll::Ready(Err(RunAttemptError::Store(error))),
            }
        }
        attempt.as_mut().poll(context)
    })
    .await
}

pub(in crate::telegram_send) fn entry_payload(entry: &OutboxEntry) -> Option<SendPayload> {
    if entry.payload_schema_version != Some(1) {
        return None;
    }
    serde_json::from_str(entry.payload_json.as_deref()?).ok()
}

/// Execute persisted snapshots using the archive store as the only media-path
/// resolver. The generic runner remains available for focused transport tests.
#[allow(clippy::too_many_arguments)]
pub async fn run_due_archived_sends<P>(
    database: &Database,
    files: &FileStore,
    transport: &ReqwestTelegramTransport,
    token: &BotToken,
    config: &TelegramConfig,
    bot_identity: &str,
    now: &str,
    on_progress: P,
) -> Result<SendRunSummary, String>
where
    P: FnMut(&str, UploadStage),
{
    run_due_sends_with_generation(
        database,
        transport,
        token,
        config,
        bot_identity,
        None,
        None,
        Some(files.archive_root()),
        || now.to_owned(),
        |entry| resolve_archived_payload(database, entry, files),
        on_progress,
    )
    .await
}

/// Execute one bounded production batch using only the active credential's
/// secret reference. Disabled sending never reads secrets or claims work.
pub async fn run_active_archived_sends<P>(
    database: &Database,
    files: &FileStore,
    transport: &ReqwestTelegramTransport,
    secrets: &dyn xarchive_telegram::SecretStore,
    config: &TelegramConfig,
    on_progress: P,
) -> Result<SendRunSummary, String>
where
    P: FnMut(&str, UploadStage),
{
    run_active_archived_sends_cooperative(
        database,
        files,
        transport,
        secrets,
        config,
        None,
        on_progress,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn run_active_archived_sends_cooperative<P>(
    database: &Database,
    files: &FileStore,
    transport: &ReqwestTelegramTransport,
    secrets: &dyn xarchive_telegram::SecretStore,
    config: &TelegramConfig,
    stop: Option<&crate::telegram_worker::WorkerStopSignal>,
    on_progress: P,
) -> Result<SendRunSummary, String>
where
    P: FnMut(&str, UploadStage),
{
    if stop.is_some_and(|signal| signal.is_stopping()) {
        return Ok(SendRunSummary::default());
    }
    if !config.enabled || config.migration_pending {
        return Ok(SendRunSummary::default());
    }
    recover_expired_claims(database, &clock::now_iso())?;
    // Reconcile completed journals before claiming. A damaged journal remains
    // isolated; it cannot prevent unrelated archives from being sent.
    let _ = reconcile_archived_send_intents(database, &clock::now_iso())?;
    let (generation, identity, reference) = database
        .active_telegram_credential_generation()
        .map_err(|_| "active credential unavailable".to_owned())?
        .ok_or("active credential missing")?;
    let secret = secrets
        .get(&reference)
        .map_err(|_| "secret store unavailable".to_owned())?
        .ok_or("active secret missing")?;
    let token = BotToken::new(secret).map_err(|_| "active secret invalid".to_owned())?;
    if database
        .active_telegram_credential_generation()
        .map_err(|_| "active credential unavailable".to_owned())?
        != Some((generation, identity.clone(), reference))
    {
        return Err("credential generation changed during secret retrieval".into());
    }
    run_due_sends_with_generation(
        database,
        transport,
        &token,
        config,
        &identity,
        Some(generation),
        stop,
        Some(files.archive_root()),
        clock::now_iso,
        |entry| resolve_archived_payload(database, entry, files),
        on_progress,
    )
    .await
}

/// A claim token unique per run, bot and index.
pub(in crate::telegram_send) fn claim_token(bot_identity: &str, index: u32) -> String {
    let prefix: String = bot_identity.chars().take(8).collect();
    format!(
        "{}-{prefix}-{index}-{}",
        clock::now_iso(),
        std::process::id()
    )
}

#[cfg(test)]
mod purge_tests {
    use super::purge_confirmed_tweet_local_media;
    use crate::config::TelegramConfig;
    use crate::telegram_send::{ArchiveSendIntent, queue_archive_sends};
    use xarchive_storage::Database;
    use xarchive_telegram::TelegramOutboxStore;

    #[test]
    fn purge_deletes_local_media_only_when_confirmed_and_keeps_db_records() {
        let root = std::env::temp_dir().join(format!("xarchive-purge-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let tweet_dir = root.join("alice").join("2001");
        std::fs::create_dir_all(&tweet_dir).expect("mkdir");
        let media_file = tweet_dir.join("01.jpg");
        std::fs::write(&media_file, b"fake-jpeg").expect("write media");

        let db = Database::open_in_memory().expect("db");
        let row_id = db
            .insert_tweet(
                "2001",
                "https://x.com/alice/status/2001",
                "post",
                "hello",
                "2026-10-01T00:00:00Z",
            )
            .expect("insert tweet");
        let metadata = xarchive_core::ArchiveMetadata {
            schema_version: 1,
            tweet_id: "2001".into(),
            url: "https://x.com/alice/status/2001".into(),
            tweet_type: "post".into(),
            author: xarchive_core::ArchiveAuthor {
                user_id: None,
                username: Some("alice".into()),
                display_name: None,
            },
            created_at: None,
            text: "hello".into(),
            media: vec![xarchive_core::ArchiveMedia {
                index: 1,
                media_id: Some("m1".into()),
                media_type: "photo".into(),
                file: "alice/2001/01.jpg".into(),
                mime_type: Some("image/jpeg".into()),
                size_bytes: 9,
                sha256: "abc".into(),
            }],
            archived_at: "2026-10-01T00:00:00Z".into(),
            reply_to: None,
            quoted_tweet: None,
        };
        db.update_tweet_metadata(row_id, &metadata, "alice/2001")
            .expect("update metadata");
        db.insert_media(row_id, &metadata.media[0], "2026-10-01T00:00:00Z")
            .expect("insert media");

        let config = TelegramConfig {
            enabled: true,
            chat_id: "-100".into(),
            delete_local_files_after_confirmed: true,
            ..Default::default()
        };
        let intent = ArchiveSendIntent::from_archive_metadata(
            row_id,
            "alice/2001".into(),
            &metadata,
            &config,
            "bot1",
        )
        .expect("intent");
        queue_archive_sends(&db, &intent, "2026-10-01T00:00:00Z").expect("queue");

        // Case 1: UNKNOWN state must NOT delete local files
        let claimed = db
            .claim_due_outbox(
                "bot1",
                "tok1",
                "2026-10-01T00:00:01Z",
                "2026-10-01T00:05:00Z",
            )
            .expect("claim")
            .expect("entry");
        let key = claimed.idempotency_key.clone();
        db.record_outbox_unknown("tok1", "timeout", None, "net", "2026-10-01T00:00:02Z")
            .expect("mark unknown");
        purge_confirmed_tweet_local_media(
            &db,
            &root,
            "bot1",
            "-100",
            row_id,
            "2026-10-02T00:00:00Z",
        );
        assert!(media_file.exists(), "UNKNOWN must never delete local media");
        assert!(
            db.get_archived_tweet_detail("2001")
                .unwrap()
                .unwrap()
                .card
                .local_media_purged_at
                .is_none()
        );

        // Case 2: All entries confirmed SENT with telegram_message_id deletes local media & empty dir, keeps DB record
        db.claim_outbox(
            "bot1",
            &key,
            "tok2",
            "2026-10-01T00:01:00Z",
            "2026-10-01T00:05:00Z",
        )
        .expect("reclaim")
        .expect("entry");
        db.record_outbox_sent("tok2", "999", None, "2026-10-01T00:01:01Z")
            .expect("mark sent");
        // Mark any remaining planned entries (e.g. media after text) as SENT too
        let mut idx = 3;
        while let Some(_next) = db
            .claim_due_outbox(
                "bot1",
                &format!("tok{idx}"),
                "2026-10-01T00:01:02Z",
                "2026-10-01T00:05:00Z",
            )
            .expect("claim next")
        {
            db.record_outbox_sent(
                &format!("tok{idx}"),
                &format!("{}", 999 + idx),
                None,
                "2026-10-01T00:01:03Z",
            )
            .expect("mark next sent");
            idx += 1;
        }
        purge_confirmed_tweet_local_media(
            &db,
            &root,
            "bot1",
            "-100",
            row_id,
            "2026-10-02T00:00:00Z",
        );
        assert!(
            !media_file.exists(),
            "confirmed SENT must delete local media"
        );
        assert!(!tweet_dir.exists(), "empty tweet dir should be cleaned up");
        let detail = db.get_archived_tweet_detail("2001").unwrap().unwrap();
        assert_eq!(
            detail.card.local_media_purged_at.as_deref(),
            Some("2026-10-02T00:00:00Z")
        );
        assert_eq!(detail.media.len(), 1, "DB media metadata must be preserved");

        let _ = std::fs::remove_dir_all(&root);
    }
}
