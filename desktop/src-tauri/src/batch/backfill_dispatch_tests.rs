use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use xarchive_core::{ArchiveAuthor, ArchiveMetadata};
use xarchive_protocol::{DiscoveryCandidate, DiscoveryStats};
use xarchive_storage::{CreateAccountBatch, Database, FileStore};

use super::{
    BatchFilters, SKIP_ALREADY_ARCHIVED, SKIP_BEYOND_LIMIT, dispatch_batch_pass,
    persist_discovered_candidates,
};
use crate::production::DiscoveryOutcome;

const NOW: &str = "2026-12-30T10:00:00Z";

fn temp_root(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "xarchive-bf-dispatch-{label}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(dir.join("config")).expect("temp root");
    dir
}

fn candidate(tweet_id: &str, created_at: &str) -> DiscoveryCandidate {
    DiscoveryCandidate {
        tweet_id: tweet_id.to_owned(),
        url: format!("https://x.com/alice/status/{tweet_id}"),
        created_at: Some(created_at.to_owned()),
        tweet_type: "post".to_owned(),
        is_repost: false,
        has_media: true,
        media_count: 1,
        user_id: Some("42".to_owned()),
        username: Some("alice".to_owned()),
    }
}

fn candidate_text_only(tweet_id: &str, created_at: &str) -> DiscoveryCandidate {
    DiscoveryCandidate {
        tweet_id: tweet_id.to_owned(),
        url: format!("https://x.com/alice/status/{tweet_id}"),
        created_at: Some(created_at.to_owned()),
        tweet_type: "post".to_owned(),
        is_repost: false,
        has_media: false,
        media_count: 0,
        user_id: Some("42".to_owned()),
        username: Some("alice".to_owned()),
    }
}

fn discovery_outcome(candidates: Vec<DiscoveryCandidate>, stop_reason: &str) -> DiscoveryOutcome {
    let count = candidates.len() as u64;
    DiscoveryOutcome {
        candidates_found: count,
        candidates,
        stats: Some(DiscoveryStats {
            raw_records: count,
            parsed_records: count,
            rejected_records: 0,
            filtered_records: 0,
            emitted_candidates: count,
            stop_reason: stop_reason.to_owned(),
        }),
    }
}

fn open_watch_batch(database: &Database, batch_id: &str, limit: u32) {
    let filters_json = BatchFilters {
        include_reposts: true,
        include_without_media: true,
        limit: Some(limit),
        ..BatchFilters::default()
    }
    .to_json()
    .expect("filters json");
    let output_settings = crate::executor::OutputSettings::default();
    database
        .create_account_batch(CreateAccountBatch {
            id: batch_id,
            username: "bookmarks",
            profile_url: "https://x.com/i/bookmarks",
            browser: None,
            profile: None,
            filters_json: &filters_json,
            output_settings: &output_settings,
            downloader_arguments_json: r#"{"gallery_dl":[],"aria2":[],"policy_version":1,"tool_compatibility":{"aria2":null,"gallery_dl":null}}"#,
        })
        .expect("create watch batch");
}

struct HoldingExecution {
    release: Arc<AtomicBool>,
}

impl crate::executor::JobExecution for HoldingExecution {
    fn execute(
        &mut self,
        _job: &crate::executor::JobSnapshot,
        cancellation: &crate::executor::CancellationToken,
    ) -> Result<crate::executor::JobExecutionResult, crate::executor::JobExecutionError> {
        while !self.release.load(Ordering::SeqCst) && !cancellation.is_cancelled() {
            std::thread::sleep(Duration::from_millis(5));
        }
        Err(crate::executor::JobExecutionError {
            error_code: "TEST_RELEASED".to_owned(),
            error_message: "test released".to_owned(),
            persistence_already_updated: false,
        })
    }
}

struct HoldingFactory {
    release: Arc<AtomicBool>,
}

impl crate::executor::JobExecutionFactory for HoldingFactory {
    fn create(
        &self,
        _job_id: &str,
        _job: &crate::executor::JobSnapshot,
    ) -> Result<Box<dyn crate::executor::JobExecution>, crate::executor::ExecutorError> {
        Ok(Box::new(HoldingExecution {
            release: self.release.clone(),
        }))
    }

    fn create_for_attempt(
        &self,
        _identity: &xarchive_workflow::AttemptIdentity,
        _snapshot: &crate::executor::JobSnapshot,
    ) -> Result<Box<dyn crate::executor::JobExecution>, crate::executor::AttemptCreationError> {
        Ok(Box::new(HoldingExecution {
            release: self.release.clone(),
        }))
    }
}

fn seed_archived_tweet(database: &Database, root: &std::path::Path, uid: i64, tid: &str) {
    let dir = root.join(format!("Tweets/alice/{tid}"));
    fs::create_dir_all(&dir).expect("archive dir");
    fs::write(dir.join("metadata.json"), "{}").expect("metadata file");
    let row = database
        .insert_tweet_for_user(
            tid,
            &format!("https://x.com/alice/status/{tid}"),
            "post",
            "archived",
            Some(uid),
            NOW,
        )
        .expect("insert tweet");
    let meta = ArchiveMetadata {
        schema_version: 1,
        tweet_id: tid.to_owned(),
        url: format!("https://x.com/alice/status/{tid}"),
        tweet_type: "post".to_owned(),
        author: ArchiveAuthor {
            user_id: Some("42".to_owned()),
            username: Some("alice".to_owned()),
            display_name: Some("Alice".to_owned()),
        },
        created_at: Some("2026-12-30T09:00:00Z".to_owned()),
        text: "archived".to_owned(),
        media: Vec::new(),
        archived_at: "2026-12-30T09:01:00Z".to_owned(),
        reply_to: None,
        quoted_tweet: None,
    };
    database
        .update_tweet_metadata(row, &meta, &format!("Tweets/alice/{tid}"))
        .expect("update metadata");
}

#[test]
fn backfill_reused_active_jobs_do_not_consume_new_create_quota() {
    let root = temp_root("reused-quota");
    let database_path = root.join("config/archive.sqlite3");
    let database = Database::open(&database_path).expect("database");
    let files = FileStore::new(&root).expect("files");
    let release = Arc::new(AtomicBool::new(false));
    let executor = crate::executor::JobExecutor::with_capacity_and_factory(
        128,
        Arc::new(HoldingFactory {
            release: release.clone(),
        }),
    );
    let service = crate::executor::ArchiveApplicationService::new(&executor);

    let active_26: Vec<_> = (0..26)
        .map(|i| {
            let tid = format!("{}", 2_200_000_000_000_000_100_u64 - i as u64);
            candidate(&tid, &format!("2026-12-30T10:{:02}:00Z", 59 - i))
        })
        .collect();
    let unknown_26: Vec<_> = (26..52)
        .map(|i| {
            let tid = format!("{}", 2_200_000_000_000_000_100_u64 - i as u64);
            candidate(&tid, &format!("2026-12-30T09:{:02}:00Z", 59 - (i - 26)))
        })
        .collect();

    // Round 1: seed 26 active jobs (staying QUEUED/DOWNLOADING).
    open_watch_batch(&database, "bf-r1", 26);
    persist_discovered_candidates(
        &database,
        "bf-r1",
        &discovery_outcome(active_26.clone(), "MAX_CANDIDATES"),
    )
    .unwrap();
    let pass1 = dispatch_batch_pass(&database, &files, &service, &database_path, "bf-r1", 26)
        .expect("pass1");
    assert_eq!(pass1.created, 26);
    assert_eq!(pass1.reused, 0);
    assert_eq!(pass1.filtered_limit_count, 0);

    // Round 2 (Backfill): 26 active + 26 unknown -> created=26, reused=26, filtered_limit=0.
    let mut combined_52 = active_26.clone();
    combined_52.extend(unknown_26);
    open_watch_batch(&database, "bf-r2", 26);
    persist_discovered_candidates(
        &database,
        "bf-r2",
        &discovery_outcome(combined_52, "MAX_NEW_CANDIDATES"),
    )
    .unwrap();
    let pass2 = dispatch_batch_pass(&database, &files, &service, &database_path, "bf-r2", 26)
        .expect("pass2");
    assert_eq!(pass2.created, 26);
    assert_eq!(pass2.reused, 26);
    assert_eq!(pass2.submitted, 52);
    assert_eq!(pass2.skipped, 0);
    assert_eq!(pass2.filtered_limit_count, 0);

    // All 52 distinct jobs exist in SQLite with zero duplicates.
    let all_jobs = database.list_recent_jobs(200).expect("list jobs");
    assert_eq!(all_jobs.len(), 52);

    // Round 3: all 26 active known -> created=0, reused=26, 0 duplicate jobs.
    open_watch_batch(&database, "bf-all-known", 26);
    persist_discovered_candidates(
        &database,
        "bf-all-known",
        &discovery_outcome(active_26, "SOURCE_EXHAUSTED"),
    )
    .unwrap();
    let pass3 = dispatch_batch_pass(
        &database,
        &files,
        &service,
        &database_path,
        "bf-all-known",
        26,
    )
    .expect("pass3");
    assert_eq!(pass3.created, 0);
    assert_eq!(pass3.reused, 26);
    assert_eq!(pass3.submitted, 26);
    assert_eq!(pass3.filtered_limit_count, 0);
    assert_eq!(database.list_recent_jobs(200).expect("list jobs").len(), 52);

    release.store(true, Ordering::SeqCst);
    let _ = service.shutdown();
    let _ = fs::remove_dir_all(root);
}

#[test]
fn backfill_archived_and_active_leave_full_quota_for_unknown_and_count_filtered_limit() {
    let root = temp_root("archived-active-overflow");
    let database_path = root.join("config/archive.sqlite3");
    let database = Database::open(&database_path).expect("database");
    let files = FileStore::new(&root).expect("files");
    let release = Arc::new(AtomicBool::new(false));
    let executor = crate::executor::JobExecutor::with_capacity_and_factory(
        128,
        Arc::new(HoldingFactory {
            release: release.clone(),
        }),
    );
    let service = crate::executor::ArchiveApplicationService::new(&executor);

    let uid = database
        .upsert_user("42", Some("alice"), Some("Alice"), NOW)
        .expect("user");

    // 3 committed archived tweets
    let mut archived_3 = Vec::new();
    for i in 0..3 {
        let tid = format!("{}", 2_300_000_000_000_000_100_u64 - i as u64);
        seed_archived_tweet(&database, &root, uid, &tid);
        archived_3.push(candidate_text_only(
            &tid,
            &format!("2026-12-30T10:{:02}:00Z", 59 - i),
        ));
    }

    // 23 active jobs
    let active_23: Vec<_> = (3..26)
        .map(|i| {
            let tid = format!("{}", 2_300_000_000_000_000_100_u64 - i as u64);
            candidate(&tid, &format!("2026-12-30T10:{:02}:00Z", 59 - i))
        })
        .collect();
    open_watch_batch(&database, "bf-seed-23", 26);
    persist_discovered_candidates(
        &database,
        "bf-seed-23",
        &discovery_outcome(active_23.clone(), "MAX_CANDIDATES"),
    )
    .unwrap();
    let seed_pass = dispatch_batch_pass(
        &database,
        &files,
        &service,
        &database_path,
        "bf-seed-23",
        26,
    )
    .expect("seed");
    assert_eq!(seed_pass.created, 23);

    // 3 archived + 23 active + 26 unknown -> created=26, reused=23, skipped(ALREADY_ARCHIVED)=3, filtered_limit=0
    let unknown_26: Vec<_> = (26..52)
        .map(|i| {
            let tid = format!("{}", 2_300_000_000_000_000_100_u64 - i as u64);
            candidate(&tid, &format!("2026-12-30T09:{:02}:00Z", 59 - (i - 26)))
        })
        .collect();
    let mut mixed_52 = archived_3;
    mixed_52.extend(active_23.clone());
    mixed_52.extend(unknown_26);

    open_watch_batch(&database, "bf-mix-52", 26);
    persist_discovered_candidates(
        &database,
        "bf-mix-52",
        &discovery_outcome(mixed_52, "MAX_NEW_CANDIDATES"),
    )
    .unwrap();
    let mix_pass =
        dispatch_batch_pass(&database, &files, &service, &database_path, "bf-mix-52", 26)
            .expect("mix_pass");
    assert_eq!(mix_pass.created, 26);
    assert_eq!(mix_pass.reused, 23);
    assert_eq!(mix_pass.submitted, 49);
    assert_eq!(mix_pass.skipped, 3);
    assert_eq!(mix_pass.filtered_limit_count, 0);
    let skipped_rows = database
        .list_batch_candidates("bf-mix-52", Some("SKIPPED"), 10)
        .expect("skipped rows");
    assert_eq!(skipped_rows.len(), 3);
    assert!(
        skipped_rows
            .iter()
            .all(|row| row.skip_reason.as_deref() == Some(SKIP_ALREADY_ARCHIVED))
    );

    // Overflow scenario: 23 active + 30 brand-new unknown (limit=26) -> created=26, reused=23, filtered_limit_count=4
    let unknown_30: Vec<_> = (100..130)
        .map(|i| {
            let tid = format!("{}", 2_300_000_000_000_000_000_u64 - i as u64);
            candidate(&tid, &format!("2026-12-30T08:{:02}:00Z", 59 - (i - 100)))
        })
        .collect();
    let mut overflow_53 = active_23;
    overflow_53.extend(unknown_30);

    open_watch_batch(&database, "bf-overflow", 26);
    persist_discovered_candidates(
        &database,
        "bf-overflow",
        &discovery_outcome(overflow_53, "SOURCE_EXHAUSTED"),
    )
    .unwrap();
    let overflow_pass = dispatch_batch_pass(
        &database,
        &files,
        &service,
        &database_path,
        "bf-overflow",
        26,
    )
    .expect("overflow_pass");
    assert_eq!(overflow_pass.created, 26);
    assert_eq!(overflow_pass.reused, 23);
    assert_eq!(overflow_pass.submitted, 49);
    assert_eq!(overflow_pass.filtered_limit_count, 4);
    assert_eq!(overflow_pass.skipped, 4);
    let filtered_rows = database
        .list_batch_candidates("bf-overflow", Some("SKIPPED"), 10)
        .expect("filtered rows");
    assert_eq!(filtered_rows.len(), 4);
    assert!(
        filtered_rows
            .iter()
            .all(|row| row.skip_reason.as_deref() == Some(SKIP_BEYOND_LIMIT))
    );

    release.store(true, Ordering::SeqCst);
    let _ = service.shutdown();
    let _ = fs::remove_dir_all(root);
}
