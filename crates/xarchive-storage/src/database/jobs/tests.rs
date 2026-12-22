use crate::Database;

#[test]
fn clear_terminal_jobs_deletes_finished_jobs_and_keeps_active_jobs() {
    let mut db = Database::open_in_memory().expect("open in-memory db");
    let tweet1 = db
        .insert_tweet(
            "9001",
            "https://x.com/u/status/9001",
            "post",
            "done",
            "2026-12-01T00:00:00Z",
        )
        .unwrap();
    let tweet2 = db
        .insert_tweet(
            "9002",
            "https://x.com/u/status/9002",
            "post",
            "active",
            "2026-12-02T00:00:00Z",
        )
        .unwrap();
    db.create_archive_job("job-done-1", tweet1, "2026-12-01T00:00:00Z")
        .unwrap();
    db.fail_job(
        "job-done-1",
        xarchive_core::JobState::Failed,
        "ERR",
        "failed",
        "2026-12-01T00:01:00Z",
    )
    .unwrap();
    db.create_archive_job("job-active-1", tweet2, "2026-12-02T00:00:00Z")
        .unwrap();

    let deleted = db.clear_terminal_jobs().unwrap();
    assert_eq!(deleted, 1);
    assert!(db.job_summary("job-done-1").unwrap().is_none());
    assert!(db.job_summary("job-active-1").unwrap().is_some());
}

#[test]
fn mark_orphan_job_interrupted_transitions_active_job_and_ignores_terminal_job() {
    let mut db = Database::open_in_memory().expect("open in-memory db");
    let tweet1 = db
        .insert_tweet(
            "9003",
            "https://x.com/u/status/9003",
            "post",
            "orphan",
            "2026-12-03T00:00:00Z",
        )
        .unwrap();
    db.create_archive_job("job-orphan-1", tweet1, "2026-12-03T00:00:00Z")
        .unwrap();
    db.transition_job(
        "job-orphan-1",
        xarchive_core::JobState::Validating,
        "2026-12-03T00:00:05Z",
    )
    .unwrap();

    let changed = db
        .mark_orphan_job_interrupted("job-orphan-1", "2026-12-03T00:01:00Z")
        .unwrap();
    assert!(changed);
    let summary = db.job_summary("job-orphan-1").unwrap().unwrap();
    assert_eq!(summary.state, xarchive_core::JobState::Interrupted);
    assert_eq!(
        summary.last_error_code.as_deref(),
        Some("ORPHAN_INTERRUPTED")
    );

    let changed_again = db
        .mark_orphan_job_interrupted("job-orphan-1", "2026-12-03T00:02:00Z")
        .unwrap();
    assert!(!changed_again);
}

#[test]
fn begin_archive_attempt_fails_closed_when_sqlite_cas_loses() {
    let mut db = Database::open_in_memory().expect("open in-memory db");
    let tweet = db
        .insert_tweet(
            "9004",
            "https://x.com/u/status/9004",
            "post",
            "cas-loss",
            "2026-12-03T00:00:00Z",
        )
        .unwrap();
    db.create_archive_job("job-cas-1", tweet, "2026-12-03T00:00:00Z")
        .unwrap();
    assert_eq!(
        db.begin_archive_attempt("job-cas-1", "2026-12-03T00:00:01Z")
            .unwrap(),
        1
    );
    db.execute_batch(
        "CREATE TRIGGER test_cas_loss BEFORE UPDATE OF attempt_count ON jobs
         WHEN OLD.id = 'job-cas-1' AND NEW.attempt_count = OLD.attempt_count + 1
         BEGIN SELECT RAISE(IGNORE); END;",
    )
    .unwrap();
    let err = db
        .begin_archive_attempt("job-cas-1", "2026-12-03T00:00:02Z")
        .expect_err("CAS loss must return Err instead of claiming attempt 2");
    assert!(matches!(err, crate::StorageError::InvalidState(_)));
    assert_eq!(db.archive_attempt("job-cas-1").unwrap(), 1);
}
