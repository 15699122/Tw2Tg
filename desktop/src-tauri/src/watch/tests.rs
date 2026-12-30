use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Barrier, Mutex};
use std::thread;
use std::time::Duration;

use xarchive_storage::{Database, UpsertWatchTarget, WatchTargetRecord};

use crate::clock::{Clock, format_epoch_seconds};
use crate::config::WatchConfig;
use crate::executor::{CancellationToken, QueuePauseState};

use super::runner::{WatchRunOutcome, WatchRunner};
use super::scheduler::{JitterSource, QueuePauseProbe, WatchEventSink, WatchScheduler};
use super::{WatchRunEvent, WatchRuntimeStatus};

struct SteppingClock {
    epoch: AtomicI64,
    step: i64,
}

impl SteppingClock {
    fn new(start_epoch: i64, step: i64) -> Self {
        Self {
            epoch: AtomicI64::new(start_epoch),
            step,
        }
    }
}

impl Clock for SteppingClock {
    fn now_iso(&self) -> String {
        let current = self.epoch.fetch_add(self.step, Ordering::SeqCst);
        format_epoch_seconds(current)
    }
}

struct ZeroJitter;
impl JitterSource for ZeroJitter {
    fn sample_unit_signed(&self) -> f64 {
        0.0
    }
}

struct FakeQueuePauseProbe {
    paused: AtomicBool,
}

impl FakeQueuePauseProbe {
    fn new(paused: bool) -> Self {
        Self {
            paused: AtomicBool::new(paused),
        }
    }
}

impl QueuePauseProbe for FakeQueuePauseProbe {
    fn current(&self) -> QueuePauseState {
        if self.paused.load(Ordering::SeqCst) {
            QueuePauseState {
                paused: true,
                reason: Some("HTTP 429 rate limited".to_owned()),
                error_class: Some("RATE_LIMITED".to_owned()),
                job_id: None,
                paused_at: Some("2026-12-23T12:00:00Z".to_owned()),
            }
        } else {
            QueuePauseState {
                paused: false,
                reason: None,
                error_class: None,
                job_id: None,
                paused_at: None,
            }
        }
    }
}

#[derive(Default)]
struct RecordingEventSink {
    statuses: Mutex<Vec<WatchRuntimeStatus>>,
    runs: Mutex<Vec<WatchRunEvent>>,
}

impl WatchEventSink for RecordingEventSink {
    fn emit_status_changed(&self, status: &WatchRuntimeStatus) {
        self.statuses.lock().expect("lock").push(status.clone());
    }

    fn emit_run_completed(&self, event: &WatchRunEvent) {
        self.runs.lock().expect("lock").push(event.clone());
    }
}

struct FakeWatchRunner {
    outcomes: Mutex<VecDeque<WatchRunOutcome>>,
    gate: Option<(Arc<Barrier>, Arc<Barrier>)>,
    saw_cancelled: AtomicBool,
}

impl FakeWatchRunner {
    fn with_outcomes(outcomes: Vec<WatchRunOutcome>) -> Self {
        Self {
            outcomes: Mutex::new(outcomes.into()),
            gate: None,
            saw_cancelled: AtomicBool::new(false),
        }
    }

    fn with_barrier(outcome: WatchRunOutcome, enter: Arc<Barrier>, exit: Arc<Barrier>) -> Self {
        Self {
            outcomes: Mutex::new(vec![outcome].into()),
            gate: Some((enter, exit)),
            saw_cancelled: AtomicBool::new(false),
        }
    }
}

impl WatchRunner for FakeWatchRunner {
    fn execute_target(
        &self,
        _database: &Database,
        _target: &WatchTargetRecord,
        _config: &WatchConfig,
        cancellation: &CancellationToken,
    ) -> WatchRunOutcome {
        if let Some((enter, exit)) = &self.gate {
            enter.wait();
            exit.wait();
        }
        if cancellation.is_cancelled() {
            self.saw_cancelled.store(true, Ordering::SeqCst);
        }
        self.outcomes
            .lock()
            .expect("outcomes")
            .pop_front()
            .unwrap_or(WatchRunOutcome::Succeeded {
                batch_id: Some("watch-fake-default".to_owned()),
                discovered_count: 0,
                new_enqueued_count: 0,
                created_count: 0,
                reused_count: 0,
                skipped_count: 0,
                filtered_limit_count: 0,
                stop_reason: None,
                discovery_stats: None,
                latest_tweet_id: None,
            })
    }
}

fn temp_db_path(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xarchive-watch-test-{label}-{}-{}",
        std::process::id(),
        crate::runtime::timestamp_marker()
    ));
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir.join("archive.sqlite3")
}

fn seed_target(db_path: &PathBuf, username: &str, next_run_at: Option<&str>) -> WatchTargetRecord {
    let db = Database::open(db_path).expect("open db");
    db.upsert_watch_target(
        &UpsertWatchTarget {
            id: None,
            source_type: None,
            source_key: None,
            username: username.to_owned(),
            profile_url: format!("https://x.com/{username}"),
            enabled: true,
            interval_minutes: 60,
            include_reposts: false,
            include_without_media: false,
            media_kind: Some("media".to_owned()),
            tags: vec!["watch".to_owned()],
            browser: None,
            profile: None,
            next_run_at: next_run_at.map(str::to_owned),
        },
        "2026-12-23T09:00:00Z",
    )
    .expect("seed target")
}

#[test]
fn scheduled_poll_advances_watermark_with_u64_snowflake_and_records_run() {
    let db_path = temp_db_path("scheduled-success");
    let target = seed_target(&db_path, "alice", Some("2026-12-23T10:00:00Z"));
    let runner = Arc::new(FakeWatchRunner::with_outcomes(vec![
        WatchRunOutcome::Succeeded {
            batch_id: Some("watch-alice-1".to_owned()),
            discovered_count: 4,
            new_enqueued_count: 2,
            created_count: 2,
            reused_count: 1,
            skipped_count: 1,
            filtered_limit_count: 0,
            stop_reason: Some("SOURCE_EXHAUSTED".to_owned()),
            discovery_stats: None,
            latest_tweet_id: Some("1000000000000000000".to_owned()),
        },
    ]));
    let sink = Arc::new(RecordingEventSink::default());
    let cfg = WatchConfig {
        enabled: true,
        ..WatchConfig::default()
    };
    let scheduler = WatchScheduler::new_with_deps(
        cfg,
        db_path.clone(),
        runner,
        sink.clone(),
        Arc::new(FakeQueuePauseProbe::new(false)),
        // 2026-12-23T12:00:00Z = 1798027200
        Arc::new(SteppingClock::new(1_798_027_200, 5)),
        Arc::new(ZeroJitter),
        Duration::from_millis(50),
    );

    let event = scheduler.poll_due_once().expect("poll").expect("due event");
    assert_eq!(event.status, "SUCCEEDED");
    assert_eq!(event.new_enqueued, 2);
    assert!(!event.needs_attention);

    let db = Database::open(&db_path).expect("db");
    let updated = db
        .get_watch_target(&target.id)
        .expect("get")
        .expect("target");
    assert_eq!(
        updated.last_seen_tweet_id.as_deref(),
        Some("1000000000000000000")
    );
    assert_eq!(updated.last_new_count, 2);
    assert_eq!(updated.consecutive_failures, 0);
    assert!(updated.last_checked_at.is_some());
    assert!(updated.next_run_at.as_deref() > updated.last_checked_at.as_deref());
    assert_eq!(sink.runs.lock().expect("runs").len(), 1);
    let _ = std::fs::remove_dir_all(db_path.parent().expect("parent"));
}

#[test]
fn manual_trigger_works_when_global_watch_disabled_and_enforces_single_flight() {
    let db_path = temp_db_path("manual-single-flight");
    let target = seed_target(&db_path, "bob", Some("2026-12-23T23:00:00Z"));
    let enter = Arc::new(Barrier::new(2));
    let exit = Arc::new(Barrier::new(2));
    let runner = Arc::new(FakeWatchRunner::with_barrier(
        WatchRunOutcome::Succeeded {
            batch_id: Some("watch-bob-1".to_owned()),
            discovered_count: 1,
            new_enqueued_count: 1,
            created_count: 1,
            reused_count: 0,
            skipped_count: 0,
            filtered_limit_count: 0,
            stop_reason: None,
            discovery_stats: None,
            latest_tweet_id: Some("200".to_owned()),
        },
        enter.clone(),
        exit.clone(),
    ));
    let sink = Arc::new(RecordingEventSink::default());
    let scheduler = Arc::new(WatchScheduler::new_with_deps(
        WatchConfig {
            enabled: false,
            ..WatchConfig::default()
        },
        db_path.clone(),
        runner,
        sink,
        Arc::new(FakeQueuePauseProbe::new(false)),
        Arc::new(SteppingClock::new(1_798_027_200, 1)),
        Arc::new(ZeroJitter),
        Duration::from_millis(50),
    ));

    let s1 = scheduler.clone();
    let tid = target.id.clone();
    let handle = thread::spawn(move || s1.trigger_target_now(&tid).expect("manual run 1"));

    enter.wait();
    // Concurrent trigger must be rejected by Single-Flight.
    let second = scheduler
        .trigger_target_now(&target.id)
        .expect("manual run 2");
    assert!(!second.accepted);
    assert!(second.reason.is_some());

    exit.wait();
    let first = handle.join().expect("join");
    assert!(first.accepted);
    assert_eq!(first.run_event.as_ref().map(|e| e.new_enqueued), Some(1));
    let _ = std::fs::remove_dir_all(db_path.parent().expect("parent"));
}

#[test]
fn queue_pause_skips_scheduled_run_without_incrementing_failures() {
    let db_path = temp_db_path("queue-paused");
    let target = seed_target(&db_path, "carol", Some("2026-12-23T10:00:00Z"));
    let runner = Arc::new(FakeWatchRunner::with_outcomes(vec![]));
    let scheduler = WatchScheduler::new_with_deps(
        WatchConfig {
            enabled: true,
            ..WatchConfig::default()
        },
        db_path.clone(),
        runner,
        Arc::new(RecordingEventSink::default()),
        Arc::new(FakeQueuePauseProbe::new(true)),
        Arc::new(SteppingClock::new(1_798_027_200, 0)),
        Arc::new(ZeroJitter),
        Duration::from_millis(50),
    );

    let event = scheduler
        .poll_due_once()
        .expect("poll")
        .expect("deferred event");
    assert_eq!(event.status, "SKIPPED_QUEUE_PAUSED");
    assert!(!event.needs_attention);

    let db = Database::open(&db_path).expect("db");
    let updated = db
        .get_watch_target(&target.id)
        .expect("get")
        .expect("target");
    assert!(updated.enabled);
    assert_eq!(updated.consecutive_failures, 0);
    assert_eq!(updated.paused_reason, None);

    let manual = scheduler.trigger_target_now(&target.id).expect("manual");
    assert!(!manual.accepted);
    let _ = std::fs::remove_dir_all(db_path.parent().expect("parent"));
}

#[test]
fn auth_error_immediately_circuit_breaks_and_reenable_recovers() {
    let db_path = temp_db_path("auth-circuit-break");
    let target = seed_target(&db_path, "dave", Some("2026-12-23T10:00:00Z"));
    let runner = Arc::new(FakeWatchRunner::with_outcomes(vec![
        WatchRunOutcome::Failed {
            batch_id: Some("watch-dave-1".to_owned()),
            error_code: Some("AUTH_REQUIRED".to_owned()),
            error_message: "HTTP 401 cookies expired".to_owned(),
        },
        WatchRunOutcome::Succeeded {
            batch_id: Some("watch-dave-2".to_owned()),
            discovered_count: 2,
            new_enqueued_count: 1,
            created_count: 1,
            reused_count: 0,
            skipped_count: 1,
            filtered_limit_count: 0,
            stop_reason: Some("SOURCE_EXHAUSTED".to_owned()),
            discovery_stats: None,
            latest_tweet_id: Some("999".to_owned()),
        },
    ]));
    let scheduler = WatchScheduler::new_with_deps(
        WatchConfig {
            enabled: true,
            ..WatchConfig::default()
        },
        db_path.clone(),
        runner,
        Arc::new(RecordingEventSink::default()),
        Arc::new(FakeQueuePauseProbe::new(false)),
        Arc::new(SteppingClock::new(1_798_027_200, 10)),
        Arc::new(ZeroJitter),
        Duration::from_millis(50),
    );

    let failed = scheduler
        .poll_due_once()
        .expect("poll")
        .expect("auth event");
    assert_eq!(failed.status, "AUTH_PAUSED");
    assert!(failed.needs_attention);

    let db = Database::open(&db_path).expect("db");
    let paused = db
        .get_watch_target(&target.id)
        .expect("get")
        .expect("target");
    assert!(!paused.enabled);
    assert_eq!(paused.paused_reason.as_deref(), Some("AUTH_REQUIRED"));
    assert_eq!(paused.consecutive_failures, 1);

    // Re-enable clears paused_reason and consecutive_failures
    let resumed = db
        .toggle_watch_target(
            &target.id,
            true,
            Some("2026-12-23T10:00:00Z"),
            "2026-12-23T12:05:00Z",
        )
        .expect("toggle")
        .expect("target");
    assert!(resumed.enabled);
    assert_eq!(resumed.paused_reason, None);
    assert_eq!(resumed.consecutive_failures, 0);

    let ok = scheduler
        .poll_due_once()
        .expect("poll 2")
        .expect("ok event");
    assert_eq!(ok.status, "SUCCEEDED");
    let _ = std::fs::remove_dir_all(db_path.parent().expect("parent"));
}

#[test]
fn rate_limit_backoff_and_max_consecutive_failures_circuit_break() {
    let db_path = temp_db_path("backoff-and-max-failures");
    let target = seed_target(&db_path, "erin", Some("2026-12-23T10:00:00Z"));
    let runner = Arc::new(FakeWatchRunner::with_outcomes(vec![
        WatchRunOutcome::Failed {
            batch_id: None,
            error_code: Some("RATE_LIMITED".to_owned()),
            error_message: "HTTP 429 Too Many Requests".to_owned(),
        },
        WatchRunOutcome::Failed {
            batch_id: None,
            error_code: Some("NETWORK_TIMEOUT".to_owned()),
            error_message: "request timed out".to_owned(),
        },
    ]));
    let scheduler = WatchScheduler::new_with_deps(
        WatchConfig {
            enabled: true,
            max_consecutive_failures: 2,
            backoff_base_minutes: 15,
            ..WatchConfig::default()
        },
        db_path.clone(),
        runner,
        Arc::new(RecordingEventSink::default()),
        Arc::new(FakeQueuePauseProbe::new(false)),
        Arc::new(SteppingClock::new(1_798_027_200, 0)),
        Arc::new(ZeroJitter),
        Duration::from_millis(50),
    );

    // 1st failure: RATE_LIMITED -> backed off 15m, still enabled
    let first = scheduler.poll_due_once().expect("poll 1").expect("event 1");
    assert_eq!(first.status, "RATE_LIMITED");
    assert!(!first.needs_attention);
    let db = Database::open(&db_path).expect("db");
    let after_1 = db
        .get_watch_target(&target.id)
        .expect("get")
        .expect("target");
    assert!(after_1.enabled);
    assert_eq!(after_1.consecutive_failures, 1);
    assert_eq!(after_1.next_run_at.as_deref(), Some("2026-12-23T12:15:00Z"));

    // 2nd failure (triggered manually): hits max_consecutive_failures=2 -> circuit break
    let second = scheduler.trigger_target_now(&target.id).expect("manual 2");
    assert!(second.accepted);
    let event_2 = second.run_event.expect("event 2");
    assert_eq!(event_2.status, "FAILED");
    assert!(event_2.needs_attention);
    let after_2 = db
        .get_watch_target(&target.id)
        .expect("get")
        .expect("target");
    assert!(!after_2.enabled);
    assert_eq!(after_2.paused_reason.as_deref(), Some("MAX_FAILURES"));
    assert_eq!(after_2.consecutive_failures, 2);

    // Graceful shutdown test
    scheduler.start_if_enabled();
    scheduler.stop();
    let _ = std::fs::remove_dir_all(db_path.parent().expect("parent"));
}

#[test]
fn discovery_plan_uses_watermark_for_accounts_and_known_ids_without_since_for_bookmarks() {
    let db = Database::open_in_memory().expect("db");
    let uid = db
        .upsert_user("7", Some("alice"), Some("Alice"), "2026-12-20T00:00:00Z")
        .unwrap();
    let row = db
        .insert_tweet_for_user(
            "1800000000000000500",
            "https://x.com/alice/status/1800000000000000500",
            "post",
            "archived",
            Some(uid),
            "2026-12-20T00:00:00Z",
        )
        .unwrap();
    let meta = xarchive_core::ArchiveMetadata {
        schema_version: 1,
        tweet_id: "1800000000000000500".into(),
        url: "https://x.com/alice/status/1800000000000000500".into(),
        tweet_type: "post".into(),
        author: xarchive_core::ArchiveAuthor {
            user_id: Some("7".into()),
            username: Some("alice".into()),
            display_name: Some("Alice".into()),
        },
        created_at: Some("2026-12-20T00:00:00Z".into()),
        text: "archived".into(),
        media: Vec::new(),
        archived_at: "2026-12-20T01:00:00Z".into(),
        reply_to: None,
        quoted_tweet: None,
    };
    db.update_tweet_metadata(row, &meta, "Tweets/alice/1800000000000000500")
        .unwrap();

    let mut account_target = db
        .upsert_watch_target(
            &UpsertWatchTarget {
                username: "alice".to_owned(),
                profile_url: "https://x.com/alice".to_owned(),
                enabled: true,
                interval_minutes: 60,
                ..UpsertWatchTarget::default()
            },
            "2026-12-23T10:00:00Z",
        )
        .unwrap();
    account_target.last_checked_at = Some("2026-12-23T12:00:00Z".to_owned());
    account_target.last_seen_tweet_id = Some("1800000000000000900".to_owned());

    let bookmarks_target = db
        .upsert_watch_target(
            &UpsertWatchTarget {
                source_type: Some(xarchive_storage::WATCH_SOURCE_BOOKMARKS.to_owned()),
                enabled: true,
                interval_minutes: 30,
                ..UpsertWatchTarget::default()
            },
            "2026-12-23T10:00:00Z",
        )
        .unwrap();

    let config = WatchConfig {
        max_tweets_per_run: 50,
        lookback_buffer_minutes: 30,
        ..WatchConfig::default()
    };

    // Account mode: uses since lookback + stop_after_tweet_id, no known_tweet_ids.
    let (acct_filters, acct_stop) =
        super::runner::build_watch_discovery_plan(&db, &account_target, &config);
    assert_eq!(acct_filters.since.as_deref(), Some("2026-12-23T11:30:00Z"));
    assert_eq!(
        acct_stop.stop_after_tweet_id.as_deref(),
        Some("1800000000000000900")
    );
    assert_eq!(
        acct_stop.stop_before_created_at.as_deref(),
        Some("2026-12-23T11:30:00Z")
    );
    assert!(acct_stop.known_tweet_ids.is_empty());
    assert_eq!(acct_stop.max_candidates, Some(100));

    // Bookmarks mode: NEVER uses since / stop_after_tweet_id; uses known_tweet_ids + consecutive_known_stop.
    let (bm_filters, bm_stop) =
        super::runner::build_watch_discovery_plan(&db, &bookmarks_target, &config);
    assert_eq!(bm_filters.since, None);
    assert_eq!(bm_stop.stop_after_tweet_id, None);
    assert_eq!(bm_stop.stop_before_created_at, None);
    assert_eq!(
        bm_stop.known_tweet_ids,
        vec!["1800000000000000500".to_owned()]
    );
    assert_eq!(
        bm_stop.consecutive_known_stop,
        Some(super::runner::DEFAULT_BOOKMARKS_CONSECUTIVE_KNOWN_STOP)
    );
    assert_eq!(bm_stop.max_candidates, Some(100));
}

#[test]
fn scheduler_executes_bookmarks_target_and_emits_bookmarks_source_type() {
    let db_path = temp_db_path("bookmarks-run");
    let db = Database::open(&db_path).expect("db");
    let target = db
        .upsert_watch_target(
            &UpsertWatchTarget {
                source_type: Some(xarchive_storage::WATCH_SOURCE_BOOKMARKS.to_owned()),
                enabled: true,
                interval_minutes: 30,
                next_run_at: Some("2026-12-23T11:00:00Z".to_owned()),
                ..UpsertWatchTarget::default()
            },
            "2026-12-23T10:00:00Z",
        )
        .expect("seed bookmarks target");
    drop(db);

    let sink = Arc::new(RecordingEventSink::default());
    let scheduler = WatchScheduler::new_with_deps(
        WatchConfig {
            enabled: true,
            ..WatchConfig::default()
        },
        db_path.clone(),
        Arc::new(FakeWatchRunner::with_outcomes(vec![
            WatchRunOutcome::Succeeded {
                batch_id: Some("watch-bookmarks-1".to_owned()),
                discovered_count: 6,
                new_enqueued_count: 2,
                created_count: 2,
                reused_count: 3,
                skipped_count: 1,
                filtered_limit_count: 0,
                stop_reason: Some("KNOWN_BOUNDARY".to_owned()),
                discovery_stats: None,
                latest_tweet_id: None,
            },
        ])),
        sink.clone(),
        Arc::new(FakeQueuePauseProbe::new(false)),
        Arc::new(SteppingClock::new(1_798_027_200, 10)),
        Arc::new(ZeroJitter),
        Duration::from_millis(50),
    );

    let event = scheduler.poll_due_once().expect("poll").expect("event");
    assert_eq!(event.target_id, target.id);
    assert_eq!(event.source_type, xarchive_storage::WATCH_SOURCE_BOOKMARKS);
    assert_eq!(event.status, "SUCCEEDED");
    assert_eq!(event.new_enqueued, 2);

    let db = Database::open(&db_path).expect("db");
    let updated = db.get_watch_target(&target.id).unwrap().unwrap();
    assert_eq!(updated.last_seen_tweet_id, None);
    assert_eq!(
        updated.last_checked_at.as_deref(),
        Some("2026-12-23T12:00:10Z")
    );
    let _ = std::fs::remove_dir_all(db_path.parent().expect("parent"));
}

#[test]
fn bookmarks_discovery_plan_includes_active_jobs_and_excludes_recoverable_states() {
    let mut db = Database::open_in_memory().expect("in-memory db");
    let now = "2026-12-30T10:00:00Z";
    let uid = db
        .upsert_user("1", Some("alice"), Some("Alice"), now)
        .unwrap();
    let insert = |db: &Database, tid: &str| {
        db.insert_tweet_for_user(
            tid,
            &format!("https://x.com/alice/status/{tid}"),
            "post",
            "text",
            Some(uid),
            now,
        )
        .unwrap()
    };

    // 1 archived tweet (tweets.archived_at IS NOT NULL, even with no job row)
    let archived_row = insert(&db, "1900000000000000001");
    let meta = xarchive_core::ArchiveMetadata {
        schema_version: 1,
        tweet_id: "1900000000000000001".into(),
        url: "https://x.com/alice/status/1900000000000000001".into(),
        tweet_type: "post".into(),
        author: xarchive_core::ArchiveAuthor {
            user_id: Some("1".into()),
            username: Some("alice".into()),
            display_name: Some("Alice".into()),
        },
        created_at: Some("2026-12-20T00:00:00Z".into()),
        text: "archived".into(),
        media: Vec::new(),
        archived_at: "2026-12-20T01:00:00Z".into(),
        reply_to: None,
        quoted_tweet: None,
    };
    db.update_tweet_metadata(archived_row, &meta, "Tweets/alice/1900000000000000001")
        .unwrap();

    // 1 DOWNLOADING job + 25 QUEUED jobs (exact reproduction of Skydive P1-03 round 1)
    let downloading_id = "1900000000000000100";
    let dl_row = insert(&db, downloading_id);
    db.create_archive_job("job-dl", dl_row, now).unwrap();
    db.transition_job("job-dl", xarchive_core::JobState::Validating, now)
        .unwrap();
    db.transition_job("job-dl", xarchive_core::JobState::MetadataReady, now)
        .unwrap();
    db.transition_job("job-dl", xarchive_core::JobState::Downloading, now)
        .unwrap();

    let mut queued_ids = Vec::new();
    for idx in 1..=25 {
        let tid = format!("{}", 1_900_000_000_000_000_100_u64 + idx);
        let row = insert(&db, &tid);
        db.create_archive_job(&format!("job-q-{idx}"), row, now)
            .unwrap();
        queued_ids.push(tid);
    }

    // Recoverable / non-known states that MUST NOT block re-discovery
    let failed_row = insert(&db, "1900000000000000901");
    db.create_archive_job("job-failed", failed_row, now)
        .unwrap();
    db.fail_job(
        "job-failed",
        xarchive_core::JobState::Failed,
        "NETWORK",
        "timeout",
        now,
    )
    .unwrap();

    let auth_row = insert(&db, "1900000000000000902");
    db.create_archive_job("job-auth", auth_row, now).unwrap();
    db.fail_job(
        "job-auth",
        xarchive_core::JobState::AuthRequired,
        "AUTH_REQUIRED",
        "expired",
        now,
    )
    .unwrap();

    let cancelled_row = insert(&db, "1900000000000000903");
    db.create_archive_job("job-cancelled", cancelled_row, now)
        .unwrap();
    db.transition_job("job-cancelled", xarchive_core::JobState::Cancelled, now)
        .unwrap();

    let interrupted_row = insert(&db, "1900000000000000904");
    db.create_archive_job("job-interrupted", interrupted_row, now)
        .unwrap();
    db.transition_job("job-interrupted", xarchive_core::JobState::Interrupted, now)
        .unwrap();

    // Unarchived metadata-only tweet row
    insert(&db, "1900000000000000905");

    let bookmarks_target = db
        .upsert_watch_target(
            &UpsertWatchTarget {
                source_type: Some(xarchive_storage::WATCH_SOURCE_BOOKMARKS.to_owned()),
                enabled: true,
                interval_minutes: 30,
                ..UpsertWatchTarget::default()
            },
            now,
        )
        .unwrap();
    let config = WatchConfig {
        max_tweets_per_run: 26,
        ..WatchConfig::default()
    };

    let (_filters, stop) =
        super::runner::build_watch_discovery_plan(&db, &bookmarks_target, &config);
    let known: std::collections::HashSet<&str> =
        stop.known_tweet_ids.iter().map(String::as_str).collect();

    assert!(
        known.contains("1900000000000000001"),
        "archived tweet must be known"
    );
    assert!(
        known.contains(downloading_id),
        "DOWNLOADING job must be known"
    );
    for qid in &queued_ids {
        assert!(
            known.contains(qid.as_str()),
            "QUEUED job {qid} must be known"
        );
    }
    assert!(
        !known.contains("1900000000000000901"),
        "FAILED must not be known"
    );
    assert!(
        !known.contains("1900000000000000902"),
        "AUTH_REQUIRED must not be known"
    );
    assert!(
        !known.contains("1900000000000000903"),
        "CANCELLED must not be known"
    );
    assert!(
        !known.contains("1900000000000000904"),
        "INTERRUPTED must not be known"
    );
    assert!(
        !known.contains("1900000000000000905"),
        "unarchived tweet must not be known"
    );
}

#[test]
fn format_watch_dispatch_summary_is_sanitized_and_includes_all_counters() {
    let stats = xarchive_protocol::DiscoveryStats {
        raw_records: 5,
        parsed_records: 5,
        rejected_records: 0,
        filtered_records: 0,
        emitted_candidates: 5,
        stop_reason: "KNOWN_BOUNDARY".to_owned(),
    };
    let pass = crate::batch::BatchDispatchPass {
        submitted: 5,
        created: 0,
        reused: 5,
        skipped: 0,
        filtered_limit_count: 0,
        completed: false,
    };
    let line = super::runner::format_watch_dispatch_summary(
        "watch-bookmarks-123",
        xarchive_storage::WATCH_SOURCE_BOOKMARKS,
        26,
        5,
        Some(&stats),
        &pass,
    );
    assert!(line.contains("watch_dispatch_summary:"));
    assert!(line.contains("source_type=bookmarks"));
    assert!(line.contains("known_ids_count=26"));
    assert!(line.contains("discovered_count=5"));
    assert!(line.contains("stop_reason=KNOWN_BOUNDARY"));
    assert!(line.contains("submitted_count=5"));
    assert!(line.contains("created_count=0"));
    assert!(line.contains("reused_count=5"));
    assert!(line.contains("skipped_count=0"));
}
