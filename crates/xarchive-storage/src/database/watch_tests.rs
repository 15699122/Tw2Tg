use super::*;
use xarchive_core::JobState;

fn sample_upsert(username: &str) -> UpsertWatchTarget {
    UpsertWatchTarget {
        id: None,
        source_type: None,
        source_key: None,
        username: username.to_owned(),
        profile_url: format!("https://x.com/{}", username.trim_start_matches('@')),
        enabled: true,
        interval_minutes: 60,
        include_reposts: false,
        include_without_media: false,
        media_kind: Some("media".to_owned()),
        tags: vec!["art".to_owned(), "  art ".to_owned(), "daily".to_owned()],
        browser: None,
        profile: None,
        next_run_at: Some("2026-12-23T12:00:00Z".to_owned()),
    }
}

#[test]
fn normalizes_username_and_crud_roundtrip() {
    let db = Database::open_in_memory().expect("in-memory db");
    assert_eq!(
        normalize_watch_username("  @@Alice_01 ").unwrap(),
        "alice_01"
    );
    assert!(normalize_watch_username("@@@").is_err());

    let created = db
        .upsert_watch_target(&sample_upsert("@Alice"), "2026-12-23T10:00:00Z")
        .expect("create watch target");
    assert_eq!(created.username, "alice");
    assert_eq!(created.tags, vec!["art", "daily"]);
    assert!(created.enabled);

    let listed = db.list_watch_targets().expect("list");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, created.id);

    let due = db
        .list_due_watch_targets("2026-12-23T12:00:00Z", 10)
        .expect("due");
    assert_eq!(due.len(), 1);

    assert!(db.delete_watch_target(&created.id).expect("delete"));
    assert!(!db.delete_watch_target(&created.id).expect("delete again"));
    assert!(
        db.list_watch_targets()
            .expect("list after delete")
            .is_empty()
    );
}

#[test]
fn picks_newer_tweet_id_numerically_for_snowflakes_and_falls_back_for_non_numeric() {
    assert_eq!(
        pick_newer_tweet_id(Some("999999999999999999"), Some("1000000000000000000")).as_deref(),
        Some("1000000000000000000")
    );
    assert_eq!(
        pick_newer_tweet_id(Some("1000000000000000000"), Some("999999999999999999")).as_deref(),
        Some("1000000000000000000")
    );
    assert_eq!(
        pick_newer_tweet_id(Some("non_num_a"), Some("non_num_b")).as_deref(),
        Some("non_num_b")
    );

    let db = Database::open_in_memory().expect("in-memory db");
    let target = db
        .upsert_watch_target(&sample_upsert("bob"), "2026-12-23T10:00:00Z")
        .expect("create");
    let after_first = db
        .apply_watch_target_run_update(
            &target.id,
            &WatchTargetRunUpdate::Succeeded {
                last_checked_at: "2026-12-23T11:00:00Z".to_owned(),
                latest_tweet_id: Some("999999999999999999".to_owned()),
                next_run_at: "2026-12-23T12:00:00Z".to_owned(),
                new_enqueued_count: 3,
                batch_id: Some("watch-1".to_owned()),
                stop_reason: Some("SOURCE_EXHAUSTED".to_owned()),
                backfill_mode: None,
                updated_at: "2026-12-23T11:00:05Z".to_owned(),
            },
        )
        .expect("update 1")
        .expect("target");
    assert_eq!(
        after_first.last_seen_tweet_id.as_deref(),
        Some("999999999999999999")
    );

    let after_second = db
        .apply_watch_target_run_update(
            &target.id,
            &WatchTargetRunUpdate::Succeeded {
                last_checked_at: "2026-12-23T12:00:00Z".to_owned(),
                latest_tweet_id: Some("1000000000000000000".to_owned()),
                next_run_at: "2026-12-23T13:00:00Z".to_owned(),
                new_enqueued_count: 1,
                batch_id: Some("watch-2".to_owned()),
                stop_reason: None,
                backfill_mode: None,
                updated_at: "2026-12-23T12:00:05Z".to_owned(),
            },
        )
        .expect("update 2")
        .expect("target");
    assert_eq!(
        after_second.last_seen_tweet_id.as_deref(),
        Some("1000000000000000000")
    );
}

#[test]
fn reenabling_paused_target_clears_paused_reason_and_failure_count() {
    let db = Database::open_in_memory().expect("in-memory db");
    let target = db
        .upsert_watch_target(&sample_upsert("carol"), "2026-12-23T10:00:00Z")
        .expect("create");
    let paused = db
        .apply_watch_target_run_update(
            &target.id,
            &WatchTargetRunUpdate::Failed {
                consecutive_failures: 3,
                paused_reason: Some("AUTH_REQUIRED".to_owned()),
                disable_target: true,
                next_run_at: None,
                error_code: Some("AUTH_REQUIRED".to_owned()),
                error_message: Some("cookies expired".to_owned()),
                batch_id: None,
                stop_reason: Some("AUTH_REQUIRED".to_owned()),
                updated_at: "2026-12-23T10:30:00Z".to_owned(),
            },
        )
        .expect("pause")
        .expect("target");
    assert!(!paused.enabled);
    assert_eq!(paused.paused_reason.as_deref(), Some("AUTH_REQUIRED"));
    assert_eq!(paused.consecutive_failures, 3);

    // Re-enable via toggle_watch_target
    let resumed = db
        .toggle_watch_target(
            &target.id,
            true,
            Some("2026-12-23T11:00:00Z"),
            "2026-12-23T10:45:00Z",
        )
        .expect("toggle")
        .expect("target");
    assert!(resumed.enabled);
    assert_eq!(resumed.paused_reason, None);
    assert_eq!(resumed.consecutive_failures, 0);

    // Pause again, then re-enable via upsert_watch_target
    db.apply_watch_target_run_update(
        &target.id,
        &WatchTargetRunUpdate::Failed {
            consecutive_failures: 2,
            paused_reason: Some("MAX_FAILURES".to_owned()),
            disable_target: true,
            next_run_at: None,
            error_code: Some("NETWORK".to_owned()),
            error_message: Some("timeout".to_owned()),
            batch_id: None,
            stop_reason: None,
            updated_at: "2026-12-23T11:30:00Z".to_owned(),
        },
    )
    .expect("pause again");

    let upserted = db
        .upsert_watch_target(&sample_upsert("carol"), "2026-12-23T11:45:00Z")
        .expect("re-enable via upsert");
    assert!(upserted.enabled);
    assert_eq!(upserted.paused_reason, None);
    assert_eq!(upserted.consecutive_failures, 0);
}

#[test]
fn watch_runs_trims_to_latest_20_per_target_and_cascades_on_delete() {
    let db = Database::open_in_memory().expect("in-memory db");
    let target = db
        .upsert_watch_target(&sample_upsert("dave"), "2026-12-23T10:00:00Z")
        .expect("create");
    for idx in 0..25 {
        db.record_watch_run(&NewWatchRun {
            target_id: target.id.clone(),
            batch_id: Some(format!("watch-batch-{idx:02}")),
            trigger_kind: "scheduled".to_owned(),
            status: "SUCCEEDED".to_owned(),
            discovered_count: idx as u64,
            new_enqueued_count: 1,
            created_count: 1,
            reused_count: 0,
            skipped_count: 0,
            stop_reason: Some("KNOWN_BOUNDARY".to_owned()),
            raw_records: Some(idx as u64),
            parsed_records: Some(idx as u64),
            rejected_records: Some(0),
            filtered_records: Some(0),
            error_code: None,
            error_message: None,
            started_at: format!("2026-12-23T10:{idx:02}:00Z"),
            finished_at: format!("2026-12-23T10:{idx:02}:10Z"),
        })
        .expect("record run");
    }
    let runs = db.list_watch_runs(Some(&target.id), 50).expect("list runs");
    assert_eq!(runs.len(), WATCH_RUNS_RETENTION_LIMIT);
    assert_eq!(runs[0].batch_id.as_deref(), Some("watch-batch-24"));
    assert_eq!(runs[19].batch_id.as_deref(), Some("watch-batch-05"));

    assert!(db.delete_watch_target(&target.id).expect("delete target"));
    assert!(
        db.list_watch_runs(Some(&target.id), 50)
            .expect("runs after cascade")
            .is_empty()
    );
}

#[test]
fn migration_0027_to_0028_preserves_watch_runs_and_passes_foreign_key_check() {
    let conn = rusqlite::Connection::open_in_memory().expect("mem conn");
    conn.execute_batch(
        "PRAGMA foreign_keys = ON;
         CREATE TABLE schema_migrations (version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL);",
    )
    .unwrap();
    for (idx, sql) in crate::connection::MIGRATIONS.iter().take(27).enumerate() {
        let ver = (idx + 1) as i64;
        conn.execute_batch(sql).unwrap();
        conn.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, '2026-12-23T00:00:00Z')",
            [ver],
        )
        .unwrap();
    }
    conn.execute(
        "INSERT INTO watch_targets (id, username, profile_url, enabled, interval_minutes, created_at, updated_at)
         VALUES ('watch-alice', 'alice', 'https://x.com/alice', 1, 60, '2026-12-23T00:00:00Z', '2026-12-23T00:00:00Z')",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO watch_runs (target_id, batch_id, trigger_kind, status, discovered_count, new_enqueued_count, started_at, finished_at)
         VALUES ('watch-alice', 'watch-alice-1', 'scheduled', 'SUCCEEDED', 5, 2, '2026-12-23T01:00:00Z', '2026-12-23T01:00:10Z')",
        [],
    )
    .unwrap();

    let upgraded = crate::connection::prepare(conn).expect("upgrade 0027 -> 0028");
    let fk_violations: Vec<String> = upgraded
        .prepare("PRAGMA foreign_key_check")
        .unwrap()
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert!(fk_violations.is_empty(), "FK violations: {fk_violations:?}");

    let db = Database {
        connection: upgraded,
    };
    let alice = db.get_watch_target("watch-alice").unwrap().expect("alice");
    assert_eq!(alice.source_type, WATCH_SOURCE_ACCOUNT);
    assert_eq!(alice.source_key, "alice");
    let runs = db.list_watch_runs(Some("watch-alice"), 20).unwrap();
    assert_eq!(runs.len(), 1, "watch_runs must survive 0028 table rebuild");
    assert_eq!(runs[0].batch_id.as_deref(), Some("watch-alice-1"));

    // Bookmarks target coexists cleanly with account targets.
    let bm = db
        .upsert_watch_target(
            &UpsertWatchTarget {
                source_type: Some(WATCH_SOURCE_BOOKMARKS.to_owned()),
                enabled: true,
                interval_minutes: 30,
                ..UpsertWatchTarget::default()
            },
            "2026-12-26T00:00:00Z",
        )
        .expect("upsert bookmarks");
    assert_eq!(bm.id, WATCH_BOOKMARKS_ID);
    assert_eq!(bm.source_type, WATCH_SOURCE_BOOKMARKS);
    assert_eq!(bm.source_key, WATCH_SOURCE_BOOKMARKS);
    assert_eq!(bm.profile_url, WATCH_BOOKMARKS_URL);
}

#[test]
fn list_recent_known_watch_tweet_ids_covers_archived_and_active_archive_jobs_only() {
    let mut db = Database::open_in_memory().expect("in-memory db");
    let now = "2026-12-30T10:00:00Z";
    assert!(db.list_recent_known_watch_tweet_ids(50).unwrap().is_empty());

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

    // 1. Archived tweet without any job row (e.g. after clear_terminal_jobs)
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

    // 2. Active/complete archive jobs across all valid known job states
    let state_paths: &[(&str, &[JobState])] = &[
        ("1900000000000000010", &[]),
        ("1900000000000000011", &[JobState::Validating]),
        (
            "1900000000000000012",
            &[JobState::Validating, JobState::MetadataReady],
        ),
        (
            "1900000000000000013",
            &[
                JobState::Validating,
                JobState::MetadataReady,
                JobState::TgMetadataSending,
            ],
        ),
        (
            "1900000000000000014",
            &[
                JobState::Validating,
                JobState::MetadataReady,
                JobState::TgMetadataSending,
                JobState::TgMetadataSent,
            ],
        ),
        (
            "1900000000000000015",
            &[
                JobState::Validating,
                JobState::MetadataReady,
                JobState::Downloading,
            ],
        ),
        (
            "1900000000000000016",
            &[
                JobState::Validating,
                JobState::MetadataReady,
                JobState::Downloading,
                JobState::Downloaded,
            ],
        ),
        (
            "1900000000000000017",
            &[
                JobState::Validating,
                JobState::MetadataReady,
                JobState::Downloading,
                JobState::Downloaded,
                JobState::TgMediaUploading,
            ],
        ),
        (
            "1900000000000000018",
            &[
                JobState::Validating,
                JobState::MetadataReady,
                JobState::Downloading,
                JobState::Downloaded,
                JobState::Complete,
            ],
        ),
    ];
    for (idx, (tid, transitions)) in state_paths.iter().enumerate() {
        let row = insert(&db, tid);
        let jid = format!("job-known-{idx}");
        db.create_archive_job(&jid, row, now).unwrap();
        for &st in *transitions {
            db.transition_job(&jid, st, now).unwrap();
        }
    }

    // 3. Recoverable / non-known states: FAILED, AUTH_REQUIRED, CANCELLED, INTERRUPTED, unarchived
    let failed_row = insert(&db, "1900000000000000901");
    db.create_archive_job("job-failed", failed_row, now)
        .unwrap();
    db.fail_job("job-failed", JobState::Failed, "ERR", "msg", now)
        .unwrap();

    let auth_row = insert(&db, "1900000000000000902");
    db.create_archive_job("job-auth", auth_row, now).unwrap();
    db.fail_job(
        "job-auth",
        JobState::AuthRequired,
        "AUTH_REQUIRED",
        "msg",
        now,
    )
    .unwrap();

    let cancelled_row = insert(&db, "1900000000000000903");
    db.create_archive_job("job-cancel", cancelled_row, now)
        .unwrap();
    db.transition_job("job-cancel", JobState::Cancelled, now)
        .unwrap();

    let interrupted_row = insert(&db, "1900000000000000904");
    db.create_archive_job("job-interrupt", interrupted_row, now)
        .unwrap();
    db.transition_job("job-interrupt", JobState::Interrupted, now)
        .unwrap();

    // Unarchived metadata-only tweet + non-archive job type
    let non_archive_row = insert(&db, "1900000000000000905");
    db.connection
        .execute(
            "INSERT INTO jobs (id, tweet_id, job_type, state, created_at, updated_at) \
             VALUES ('tg-push-1', ?1, 'telegram_push', 'QUEUED', ?2, ?2)",
            params![non_archive_row, now],
        )
        .unwrap();

    // Tweet that is BOTH archived and has a COMPLETE job must appear only once (deduplicated).
    db.create_archive_job("job-archived-dup", archived_row, now)
        .unwrap();

    let known = db.list_recent_known_watch_tweet_ids(100).unwrap();
    assert_eq!(
        known.len(),
        10,
        "expected 1 archived + 9 active/complete deduplicated IDs, got {known:?}"
    );
    let set: std::collections::HashSet<&str> = known.iter().map(String::as_str).collect();
    assert!(set.contains("1900000000000000001"));
    for (tid, _) in state_paths {
        assert!(set.contains(*tid), "expected {tid} in known set");
    }
    for excluded in [
        "1900000000000000901",
        "1900000000000000902",
        "1900000000000000903",
        "1900000000000000904",
        "1900000000000000905",
    ] {
        assert!(
            !set.contains(excluded),
            "unexpected {excluded} in known set"
        );
    }

    // Respects limit cap
    let capped = db.list_recent_known_watch_tweet_ids(3).unwrap();
    assert_eq!(capped.len(), 3);
}

#[test]
fn migration_0028_to_0029_adds_diagnostics_and_backfill_columns_losslessly() {
    let conn = rusqlite::Connection::open_in_memory().expect("mem conn");
    conn.execute_batch(
        "PRAGMA foreign_keys = ON;
         CREATE TABLE schema_migrations (version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL);",
    )
    .unwrap();
    for (idx, sql) in crate::connection::MIGRATIONS.iter().take(28).enumerate() {
        let ver = (idx + 1) as i64;
        if ver == 28 {
            conn.execute_batch("PRAGMA foreign_keys = OFF;").unwrap();
        }
        conn.execute_batch(sql).unwrap();
        if ver == 28 {
            conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        }
        conn.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, '2026-12-26T00:00:00Z')",
            [ver],
        )
        .unwrap();
    }
    conn.execute(
        "INSERT INTO watch_targets (id, source_type, source_key, username, profile_url, enabled, interval_minutes, created_at, updated_at)
         VALUES ('watch-bookmarks', 'bookmarks', 'bookmarks', 'bookmarks', 'https://x.com/i/bookmarks', 1, 60, '2026-12-26T00:00:00Z', '2026-12-26T00:00:00Z')",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO watch_runs (target_id, batch_id, trigger_kind, status, discovered_count, new_enqueued_count, started_at, finished_at)
         VALUES ('watch-bookmarks', 'watch-bm-0', 'manual', 'SUCCEEDED', 52, 26, '2026-12-26T01:00:00Z', '2026-12-26T01:00:10Z')",
        [],
    )
    .unwrap();

    let upgraded = crate::connection::prepare(conn).expect("upgrade 0028 -> 0029");
    let db = Database {
        connection: upgraded,
    };

    let bm = db
        .get_watch_target("watch-bookmarks")
        .unwrap()
        .expect("bookmarks");
    assert_eq!(bm.backfill_mode, WATCH_BACKFILL_IDLE);
    assert_eq!(bm.last_stop_reason, None);

    let legacy_runs = db.list_watch_runs(Some("watch-bookmarks"), 20).unwrap();
    assert_eq!(legacy_runs.len(), 1);
    assert_eq!(legacy_runs[0].created_count, 0);
    assert_eq!(legacy_runs[0].reused_count, 0);
    assert_eq!(legacy_runs[0].skipped_count, 0);
    assert_eq!(legacy_runs[0].stop_reason, None);
    assert_eq!(legacy_runs[0].raw_records, None);

    // set_watch_target_backfill_mode validates and persists mode transitions.
    assert!(
        db.set_watch_target_backfill_mode("watch-bookmarks", "bogus", "2026-12-30T00:00:00Z")
            .is_err()
    );
    let active = db
        .set_watch_target_backfill_mode(
            "watch-bookmarks",
            WATCH_BACKFILL_ACTIVE,
            "2026-12-30T00:00:01Z",
        )
        .unwrap()
        .expect("active");
    assert_eq!(active.backfill_mode, WATCH_BACKFILL_ACTIVE);

    // New run records full diagnostics.
    let diag = db
        .record_watch_run(&NewWatchRun {
            target_id: "watch-bookmarks".to_owned(),
            batch_id: Some("watch-bm-1".to_owned()),
            trigger_kind: "manual".to_owned(),
            status: "SUCCEEDED".to_owned(),
            discovered_count: 52,
            new_enqueued_count: 26,
            created_count: 26,
            reused_count: 0,
            skipped_count: 26,
            stop_reason: Some("MAX_NEW_CANDIDATES".to_owned()),
            raw_records: Some(54),
            parsed_records: Some(53),
            rejected_records: Some(1),
            filtered_records: Some(1),
            error_code: None,
            error_message: None,
            started_at: "2026-12-30T00:01:00Z".to_owned(),
            finished_at: "2026-12-30T00:01:12Z".to_owned(),
        })
        .unwrap();
    assert_eq!(diag.created_count, 26);
    assert_eq!(diag.reused_count, 0);
    assert_eq!(diag.skipped_count, 26);
    assert_eq!(diag.stop_reason.as_deref(), Some("MAX_NEW_CANDIDATES"));
    assert_eq!(diag.raw_records, Some(54));
    assert_eq!(diag.parsed_records, Some(53));
    assert_eq!(diag.rejected_records, Some(1));
    assert_eq!(diag.filtered_records, Some(1));
}

#[test]
fn known_watch_ids_excludes_permanent_failures_and_applies_transient_storm_cooldown() {
    let mut db = Database::open_in_memory().expect("in-memory db");
    let uid = db
        .upsert_user("1", Some("u"), Some("U"), "2026-12-30T00:00:00Z")
        .unwrap();
    let insert = |db: &Database, tweet_id: &str| {
        db.insert_tweet_for_user(
            tweet_id,
            &format!("https://x.com/u/status/{tweet_id}"),
            "post",
            "text",
            Some(uid),
            "2026-12-30T00:00:00Z",
        )
        .unwrap()
    };

    // Permanent failure (TWEET_NOT_FOUND): always suppressed in both incremental and backfill.
    let perm_row = insert(&db, "1900000000000001001");
    db.create_archive_job("job-perm-1", perm_row, "2026-12-30T01:00:00Z")
        .unwrap();
    db.fail_job(
        "job-perm-1",
        JobState::Failed,
        "TWEET_NOT_FOUND",
        "tweet deleted",
        "2026-12-30T01:00:05Z",
    )
    .unwrap();

    // High-frequency transient failure (3 recent failures within cooldown window).
    let storm_row = insert(&db, "1900000000000001002");
    for idx in 1..=3 {
        let jid = format!("job-storm-{idx}");
        let ts = format!("2026-12-30T01:5{idx}:00Z");
        db.create_archive_job(&jid, storm_row, &ts).unwrap();
        db.fail_job(&jid, JobState::Failed, "NETWORK_TIMEOUT", "timeout", &ts)
            .unwrap();
    }

    // Single transient failure (below storm threshold): always rediscovered.
    let single_row = insert(&db, "1900000000000001003");
    db.create_archive_job("job-single-1", single_row, "2026-12-30T01:55:00Z")
        .unwrap();
    db.fail_job(
        "job-single-1",
        JobState::Failed,
        "NETWORK_TIMEOUT",
        "timeout",
        "2026-12-30T01:55:05Z",
    )
    .unwrap();

    // Incremental mode with 60-min cooldown cutoff (01:00:00Z): suppresses permanent + storm, allows single.
    let inc = db
        .list_recent_known_watch_tweet_ids_for_watch(100, Some("2026-12-30T01:00:00Z"))
        .unwrap();
    assert!(inc.contains(&"1900000000000001001".to_owned()));
    assert!(inc.contains(&"1900000000000001002".to_owned()));
    assert!(!inc.contains(&"1900000000000001003".to_owned()));

    // Backfill mode (cooldown = None): still suppresses permanent TWEET_NOT_FOUND,
    // but allows storm-cooled retryable failure to be rediscovered.
    let bf = db
        .list_recent_known_watch_tweet_ids_for_watch(100, None)
        .unwrap();
    assert!(bf.contains(&"1900000000000001001".to_owned()));
    assert!(!bf.contains(&"1900000000000001002".to_owned()));
    assert!(!bf.contains(&"1900000000000001003".to_owned()));

    // Once cooldown expires (cutoff = 02:30:00Z): storm tweet is eligible again even in incremental mode.
    let expired = db
        .list_recent_known_watch_tweet_ids_for_watch(100, Some("2026-12-30T02:30:00Z"))
        .unwrap();
    assert!(expired.contains(&"1900000000000001001".to_owned()));
    assert!(!expired.contains(&"1900000000000001002".to_owned()));
}
