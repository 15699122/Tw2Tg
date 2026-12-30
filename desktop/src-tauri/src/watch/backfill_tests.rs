use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use xarchive_storage::{
    Database, UpsertWatchTarget, WATCH_BACKFILL_ACTIVE, WATCH_BACKFILL_COMPLETED,
    WATCH_BACKFILL_IDLE, WATCH_SOURCE_BOOKMARKS, WatchTargetRecord,
};

use crate::clock::{Clock, format_epoch_seconds};
use crate::config::WatchConfig;
use crate::executor::{CancellationToken, QueuePauseState};

use super::runner::{WatchRunOutcome, WatchRunner};
use super::scheduler::{JitterSource, QueuePauseProbe, WatchEventSink, WatchScheduler};
use super::{WatchRunEvent, WatchRuntimeStatus};

struct SteppingClock(AtomicI64);
impl Clock for SteppingClock {
    fn now_iso(&self) -> String {
        format_epoch_seconds(self.0.fetch_add(10, Ordering::SeqCst))
    }
}

struct ZeroJitter;
impl JitterSource for ZeroJitter {
    fn sample_unit_signed(&self) -> f64 {
        0.0
    }
}

struct UnpausedProbe;
impl QueuePauseProbe for UnpausedProbe {
    fn current(&self) -> QueuePauseState {
        QueuePauseState::default()
    }
}

struct NoopSink;
impl WatchEventSink for NoopSink {
    fn emit_status_changed(&self, _status: &WatchRuntimeStatus) {}
    fn emit_run_completed(&self, _event: &WatchRunEvent) {}
}

struct SeqRunner(Mutex<VecDeque<WatchRunOutcome>>);
impl WatchRunner for SeqRunner {
    fn execute_target(
        &self,
        _database: &Database,
        _target: &WatchTargetRecord,
        _config: &WatchConfig,
        _cancellation: &CancellationToken,
    ) -> WatchRunOutcome {
        self.0
            .lock()
            .expect("lock")
            .pop_front()
            .expect("expected queued outcome")
    }
}

fn temp_db_path(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xarchive-watch-bf-{label}-{}-{}",
        std::process::id(),
        crate::runtime::timestamp_marker()
    ));
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir.join("archive.sqlite3")
}

#[test]
fn bookmarks_backfill_plan_disables_consecutive_stop_and_sets_max_new_candidates() {
    let db_path = temp_db_path("plan");
    let db = Database::open(&db_path).expect("db");
    let now = "2026-12-30T10:00:00Z";
    let uid = db
        .upsert_user("1", Some("alice"), Some("Alice"), now)
        .unwrap();
    for i in 1..=30 {
        let tid = format!("{}", 1_900_000_000_000_000_000_u64 + i);
        let row_id = db
            .insert_tweet_for_user(
                &tid,
                &format!("https://x.com/alice/status/{tid}"),
                "post",
                "bm",
                Some(uid),
                now,
            )
            .unwrap();
        db.create_archive_job(&format!("job-bm-{i}"), row_id, now)
            .unwrap();
    }

    let bm = db
        .upsert_watch_target(
            &UpsertWatchTarget {
                source_type: Some(WATCH_SOURCE_BOOKMARKS.to_owned()),
                enabled: true,
                interval_minutes: 60,
                ..UpsertWatchTarget::default()
            },
            now,
        )
        .unwrap();
    let active_bm = db
        .set_watch_target_backfill_mode(&bm.id, WATCH_BACKFILL_ACTIVE, now)
        .unwrap()
        .unwrap();

    let cfg = WatchConfig {
        max_tweets_per_run: 26,
        ..WatchConfig::default()
    };
    let (_filters, plan) = super::runner::build_watch_discovery_plan(&db, &active_bm, &cfg);
    assert_eq!(plan.consecutive_known_stop, None);
    assert_eq!(plan.max_new_candidates, Some(26));
    assert_eq!(plan.known_tweet_ids.len(), 30);
    // scan_cap = (30 + 26 * 2).clamp(1, 2000) = 82
    assert_eq!(plan.max_candidates, Some(82));
    let _ = std::fs::remove_dir_all(db_path.parent().expect("parent"));
}

#[test]
fn backfill_completes_on_source_exhausted_persists_diagnostics_and_preserves_active_on_rate_limit()
{
    let db_path = temp_db_path("lifecycle");
    let db = Database::open(&db_path).expect("db");
    let bm = db
        .upsert_watch_target(
            &UpsertWatchTarget {
                source_type: Some(WATCH_SOURCE_BOOKMARKS.to_owned()),
                enabled: true,
                interval_minutes: 60,
                next_run_at: Some("2026-12-23T10:00:00Z".to_owned()),
                ..UpsertWatchTarget::default()
            },
            "2026-12-23T09:00:00Z",
        )
        .unwrap();
    db.set_watch_target_backfill_mode(&bm.id, WATCH_BACKFILL_ACTIVE, "2026-12-23T09:01:00Z")
        .unwrap();

    let runner = Arc::new(SeqRunner(Mutex::new(VecDeque::from(vec![
        WatchRunOutcome::Failed {
            batch_id: Some("watch-bm-rl".to_owned()),
            error_code: Some("RATE_LIMITED".to_owned()),
            error_message: "HTTP 429".to_owned(),
        },
        WatchRunOutcome::Succeeded {
            batch_id: Some("watch-bm-2".to_owned()),
            discovered_count: 52,
            new_enqueued_count: 26,
            created_count: 26,
            reused_count: 0,
            skipped_count: 26,
            filtered_limit_count: 0,
            stop_reason: Some("MAX_NEW_CANDIDATES".to_owned()),
            discovery_stats: Some(xarchive_protocol::DiscoveryStats {
                raw_records: 52,
                parsed_records: 52,
                rejected_records: 0,
                filtered_records: 0,
                emitted_candidates: 52,
                stop_reason: "MAX_NEW_CANDIDATES".to_owned(),
            }),
            latest_tweet_id: None,
        },
        WatchRunOutcome::Succeeded {
            batch_id: Some("watch-bm-3".to_owned()),
            discovered_count: 60,
            new_enqueued_count: 8,
            created_count: 8,
            reused_count: 4,
            skipped_count: 48,
            filtered_limit_count: 0,
            stop_reason: Some("SOURCE_EXHAUSTED".to_owned()),
            discovery_stats: Some(xarchive_protocol::DiscoveryStats {
                raw_records: 60,
                parsed_records: 60,
                rejected_records: 0,
                filtered_records: 0,
                emitted_candidates: 60,
                stop_reason: "SOURCE_EXHAUSTED".to_owned(),
            }),
            latest_tweet_id: None,
        },
    ]))));
    let scheduler = WatchScheduler::new_with_deps(
        WatchConfig {
            enabled: true,
            ..WatchConfig::default()
        },
        db_path.clone(),
        runner,
        Arc::new(NoopSink),
        Arc::new(UnpausedProbe),
        Arc::new(SteppingClock(AtomicI64::new(1_798_027_200))),
        Arc::new(ZeroJitter),
        Duration::from_millis(50),
    );

    // Round 1: RATE_LIMITED preserves active backfill_mode.
    assert!(scheduler.trigger_target_now(&bm.id).unwrap().accepted);
    let after1 = db.get_watch_target(&bm.id).unwrap().unwrap();
    assert_eq!(after1.backfill_mode, WATCH_BACKFILL_ACTIVE);
    assert_eq!(after1.last_stop_reason.as_deref(), Some("RATE_LIMITED"));

    // Round 2: MAX_NEW_CANDIDATES keeps active & persists diagnostics.
    assert!(scheduler.trigger_target_now(&bm.id).unwrap().accepted);
    let after2 = db.get_watch_target(&bm.id).unwrap().unwrap();
    assert_eq!(after2.backfill_mode, WATCH_BACKFILL_ACTIVE);
    assert_eq!(
        after2.last_stop_reason.as_deref(),
        Some("MAX_NEW_CANDIDATES")
    );
    let runs2 = db.list_watch_runs(Some(&bm.id), 5).unwrap();
    assert_eq!(runs2[0].created_count, 26);
    assert_eq!(runs2[0].reused_count, 0);
    assert_eq!(runs2[0].skipped_count, 26);
    assert_eq!(runs2[0].stop_reason.as_deref(), Some("MAX_NEW_CANDIDATES"));
    assert_eq!(runs2[0].raw_records, Some(52));

    // Round 3: SOURCE_EXHAUSTED auto-completes backfill_mode.
    assert!(scheduler.trigger_target_now(&bm.id).unwrap().accepted);
    let after3 = db.get_watch_target(&bm.id).unwrap().unwrap();
    assert_eq!(after3.backfill_mode, WATCH_BACKFILL_COMPLETED);
    assert_eq!(after3.last_stop_reason.as_deref(), Some("SOURCE_EXHAUSTED"));
    let runs3 = db.list_watch_runs(Some(&bm.id), 5).unwrap();
    assert_eq!(runs3[0].created_count, 8);
    assert_eq!(runs3[0].reused_count, 4);
    assert_eq!(runs3[0].skipped_count, 48);

    let _ = std::fs::remove_dir_all(db_path.parent().expect("parent"));
}

#[test]
fn source_exhausted_with_filtered_limit_keeps_backfill_active_until_zero() {
    let db_path = temp_db_path("exhausted-filtered-limit");
    let db = Database::open(&db_path).expect("db");
    let bm = db
        .upsert_watch_target(
            &UpsertWatchTarget {
                source_type: Some(WATCH_SOURCE_BOOKMARKS.to_owned()),
                enabled: true,
                interval_minutes: 60,
                next_run_at: Some("2026-12-23T10:00:00Z".to_owned()),
                ..UpsertWatchTarget::default()
            },
            "2026-12-23T09:00:00Z",
        )
        .unwrap();
    db.set_watch_target_backfill_mode(&bm.id, WATCH_BACKFILL_ACTIVE, "2026-12-23T09:01:00Z")
        .unwrap();

    let runner = Arc::new(SeqRunner(Mutex::new(VecDeque::from(vec![
        // Round 1: SOURCE_EXHAUSTED with 30 unknown (limit=26 -> 4 FILTERED_LIMIT)
        // Must NOT falsely transition backfill_mode to completed!
        WatchRunOutcome::Succeeded {
            batch_id: Some("watch-bm-trunc".to_owned()),
            discovered_count: 56,
            new_enqueued_count: 26,
            created_count: 26,
            reused_count: 26,
            skipped_count: 4,
            filtered_limit_count: 4,
            stop_reason: Some("SOURCE_EXHAUSTED".to_owned()),
            discovery_stats: Some(xarchive_protocol::DiscoveryStats {
                raw_records: 56,
                parsed_records: 56,
                rejected_records: 0,
                filtered_records: 0,
                emitted_candidates: 56,
                stop_reason: "SOURCE_EXHAUSTED".to_owned(),
            }),
            latest_tweet_id: None,
        },
        // Round 2: SOURCE_EXHAUSTED with 26 active + 8 remaining unknown -> filtered_limit=0
        // Must auto-complete backfill_mode.
        WatchRunOutcome::Succeeded {
            batch_id: Some("watch-bm-final".to_owned()),
            discovered_count: 34,
            new_enqueued_count: 8,
            created_count: 8,
            reused_count: 26,
            skipped_count: 0,
            filtered_limit_count: 0,
            stop_reason: Some("SOURCE_EXHAUSTED".to_owned()),
            discovery_stats: Some(xarchive_protocol::DiscoveryStats {
                raw_records: 34,
                parsed_records: 34,
                rejected_records: 0,
                filtered_records: 0,
                emitted_candidates: 34,
                stop_reason: "SOURCE_EXHAUSTED".to_owned(),
            }),
            latest_tweet_id: None,
        },
    ]))));
    let scheduler = WatchScheduler::new_with_deps(
        WatchConfig {
            enabled: true,
            ..WatchConfig::default()
        },
        db_path.clone(),
        runner,
        Arc::new(NoopSink),
        Arc::new(UnpausedProbe),
        Arc::new(SteppingClock(AtomicI64::new(1_798_027_200))),
        Arc::new(ZeroJitter),
        Duration::from_millis(50),
    );

    assert!(scheduler.trigger_target_now(&bm.id).unwrap().accepted);
    let after1 = db.get_watch_target(&bm.id).unwrap().unwrap();
    assert_eq!(
        after1.backfill_mode, WATCH_BACKFILL_ACTIVE,
        "SOURCE_EXHAUSTED with filtered_limit_count > 0 must stay active"
    );
    assert_eq!(after1.last_stop_reason.as_deref(), Some("SOURCE_EXHAUSTED"));

    assert!(scheduler.trigger_target_now(&bm.id).unwrap().accepted);
    let after2 = db.get_watch_target(&bm.id).unwrap().unwrap();
    assert_eq!(
        after2.backfill_mode, WATCH_BACKFILL_COMPLETED,
        "SOURCE_EXHAUSTED with filtered_limit_count == 0 must auto-complete"
    );

    let _ = std::fs::remove_dir_all(db_path.parent().expect("parent"));
}

#[test]
fn stopping_backfill_restores_incremental_known_boundary_plan() {
    let db_path = temp_db_path("stop-restore");
    let db = Database::open(&db_path).expect("db");
    let now = "2026-12-30T10:00:00Z";
    let bm = db
        .upsert_watch_target(
            &UpsertWatchTarget {
                source_type: Some(WATCH_SOURCE_BOOKMARKS.to_owned()),
                enabled: true,
                interval_minutes: 60,
                ..UpsertWatchTarget::default()
            },
            now,
        )
        .unwrap();
    let cfg = WatchConfig {
        max_tweets_per_run: 26,
        ..WatchConfig::default()
    };

    let active_bm = db
        .set_watch_target_backfill_mode(&bm.id, WATCH_BACKFILL_ACTIVE, now)
        .unwrap()
        .unwrap();
    let (_f_active, plan_active) = super::runner::build_watch_discovery_plan(&db, &active_bm, &cfg);
    assert_eq!(plan_active.consecutive_known_stop, None);
    assert_eq!(plan_active.max_new_candidates, Some(26));

    let stopped_bm = db
        .set_watch_target_backfill_mode(&bm.id, WATCH_BACKFILL_IDLE, now)
        .unwrap()
        .unwrap();
    let (_f_idle, plan_idle) = super::runner::build_watch_discovery_plan(&db, &stopped_bm, &cfg);
    assert_eq!(
        plan_idle.consecutive_known_stop,
        Some(super::runner::DEFAULT_BOOKMARKS_CONSECUTIVE_KNOWN_STOP)
    );
    assert_eq!(plan_idle.max_new_candidates, None);
    assert_eq!(plan_idle.max_candidates, Some(52));

    let _ = std::fs::remove_dir_all(db_path.parent().expect("parent"));
}
