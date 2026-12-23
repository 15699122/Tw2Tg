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
