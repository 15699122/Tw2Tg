//! `archive_recovery` — claims coverage.

use super::*;

#[test]
fn beginning_archive_attempt_rejects_terminal_jobs_without_incrementing_attempt() {
    let mut database = Database::open_in_memory().expect("database");
    let tweet_row_id = database
        .insert_tweet("123", "https://x.com/a/status/123", "post", "", "now")
        .expect("tweet");

    for (job_id, request_id, terminal_state) in [
        (
            "complete-job",
            "complete-request",
            xarchive_core::JobState::Complete,
        ),
        (
            "cancelled-job",
            "cancelled-request",
            xarchive_core::JobState::Cancelled,
        ),
    ] {
        database
            .create_archive_job_with_optional_recovery_contract(
                job_id,
                tweet_row_id,
                1,
                request_id,
                "{}",
                None,
                "now",
            )
            .expect("job");
        database
            .connection
            .execute(
                "UPDATE jobs SET state = ?1, attempt_count = 4 WHERE id = ?2",
                rusqlite::params![terminal_state.as_str(), job_id],
            )
            .expect("set terminal state");

        assert!(matches!(
            database.begin_archive_attempt(job_id, "later"),
            Err(StorageError::InvalidState(_))
        ));
        assert_eq!(
            database.archive_attempt(job_id).expect("attempt count"),
            4,
            "a terminal job must not be reactivated or have its attempt incremented"
        );
    }
}

#[test]
fn beginning_archive_attempt_fails_explicitly_on_overflow() {
    let mut database = Database::open_in_memory().expect("database");
    let tweet_row_id = database
        .insert_tweet("123", "https://x.com/a/status/123", "post", "", "now")
        .expect("tweet");
    database
        .create_archive_job_with_optional_recovery_contract(
            "overflow-job",
            tweet_row_id,
            1,
            "overflow-request",
            "{}",
            None,
            "now",
        )
        .expect("overflow job");
    database
        .connection
        .execute(
            "UPDATE jobs SET attempt_count = ?1 WHERE id = 'overflow-job'",
            [i64::from(u32::MAX)],
        )
        .expect("saturate attempt count");
    assert!(matches!(
        database.begin_archive_attempt("overflow-job", "later"),
        Err(StorageError::InvalidState(_))
    ));
    assert_eq!(
        database
            .archive_attempt("overflow-job")
            .expect("attempt count"),
        u32::MAX,
        "overflow must fail without wrapping the counter"
    );
}

#[test]
fn beginning_archive_attempt_refuses_to_bypass_a_prepared_journal() {
    let mut database = Database::open_in_memory().expect("database");
    let tweet_row_id = database
        .insert_tweet("123", "https://x.com/a/status/123", "post", "", "now")
        .expect("tweet");
    database
        .create_archive_job_with_optional_recovery_contract(
            "prepared-job",
            tweet_row_id,
            2,
            "prepared-request",
            "{}",
            Some(ArchiveRecoveryContract::InternalRenameV2),
            "now",
        )
        .expect("job");
    database
        .connection
        .execute(
            "UPDATE jobs SET attempt_count = 1, state = 'DOWNLOADING' WHERE id = 'prepared-job'",
            [],
        )
        .expect("active attempt");
    database
            .connection
            .execute(
                "INSERT INTO archive_recovery_v2 (job_id, attempt_count, tweet_row_id, archive_directory, manifest_json, manifest_sha256, rename_progress, phase, created_at, updated_at) VALUES ('prepared-job', 1, ?1, 'Tweets/123', '{}', 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa', 'PLANNED', 'PREPARED', 'now', 'now')",
                [tweet_row_id],
            )
            .expect("prepared journal");
    assert!(matches!(
        database.begin_archive_attempt("prepared-job", "later"),
        Err(StorageError::InvalidState(_))
    ));
    assert_eq!(
        database
            .archive_attempt("prepared-job")
            .expect("attempt count"),
        1,
        "a prepared journal must be recovered, not bypassed"
    );
}

#[test]
fn claiming_an_archive_job_is_atomic_against_state_and_attempt() {
    let mut database = Database::open_in_memory().expect("database");
    let tweet_row_id = database
        .insert_tweet("123", "https://x.com/a/status/123", "post", "", "now")
        .expect("tweet");
    database
        .create_archive_job_with_optional_recovery_contract(
            "claim-job",
            tweet_row_id,
            1,
            "claim-request",
            "{}",
            None,
            "now",
        )
        .expect("job");
    let events_before = database.count_job_events("claim-job").expect("events");
    assert!(
        database
            .claim_archive_job(
                "claim-job",
                0,
                xarchive_core::JobState::Queued,
                xarchive_core::JobState::Validating,
                "t1",
            )
            .expect("claim"),
        "the first claim wins the conditional state transition"
    );
    // A loser racing with a stale view observes the move and backs off.
    assert!(
        !database
            .claim_archive_job(
                "claim-job",
                0,
                xarchive_core::JobState::Queued,
                xarchive_core::JobState::Validating,
                "t2",
            )
            .expect("stale claim"),
        "a second claim against the same expected state must lose"
    );
    assert_eq!(
        database.job_state("claim-job").expect("state"),
        xarchive_core::JobState::Validating
    );
    assert_eq!(
        database.count_job_events("claim-job").expect("events"),
        events_before + 1,
        "exactly one claim writes the state-change event"
    );
}

#[test]
fn claiming_archive_attempt_atomically_advances_attempt_and_state_once() {
    let mut database = Database::open_in_memory().expect("database");
    let tweet_row_id = database
        .insert_tweet("124", "https://x.com/a/status/124", "post", "", "now")
        .expect("tweet");
    database
        .create_archive_job_with_optional_recovery_contract(
            "attempt-claim-job",
            tweet_row_id,
            1,
            "attempt-claim-request",
            "{}",
            None,
            "now",
        )
        .expect("job");
    let events_before = database
        .count_job_events("attempt-claim-job")
        .expect("events");

    assert_eq!(
        database
            .claim_archive_attempt(
                "attempt-claim-job",
                0,
                xarchive_core::JobState::Queued,
                xarchive_core::JobState::Validating,
                "claimed",
            )
            .expect("claim"),
        Some(1)
    );
    assert_eq!(
        database
            .claim_archive_attempt(
                "attempt-claim-job",
                0,
                xarchive_core::JobState::Queued,
                xarchive_core::JobState::Validating,
                "stale",
            )
            .expect("stale claim"),
        None
    );
    assert_eq!(
        database
            .archive_attempt("attempt-claim-job")
            .expect("attempt"),
        1
    );
    assert_eq!(
        database.job_state("attempt-claim-job").expect("state"),
        xarchive_core::JobState::Validating
    );
    assert_eq!(
        database
            .count_job_events("attempt-claim-job")
            .expect("events"),
        events_before + 1
    );
}

#[test]
fn claiming_archive_attempt_rejects_overflow_and_prepared_recovery() {
    let mut database = Database::open_in_memory().expect("database");
    let tweet_row_id = database
        .insert_tweet("125", "https://x.com/a/status/125", "post", "", "now")
        .expect("tweet");
    database
        .create_archive_job_with_optional_recovery_contract(
            "overflow-claim-job",
            tweet_row_id,
            1,
            "overflow-claim-request",
            "{}",
            None,
            "now",
        )
        .expect("job");
    database
        .execute_batch("UPDATE jobs SET attempt_count = 4294967295 WHERE id = 'overflow-claim-job'")
        .expect("set maximum attempt");
    assert!(matches!(
        database.claim_archive_attempt(
            "overflow-claim-job",
            u32::MAX,
            xarchive_core::JobState::Queued,
            xarchive_core::JobState::Validating,
            "overflow",
        ),
        Err(StorageError::InvalidState(_))
    ));
    assert_eq!(
        database
            .archive_attempt("overflow-claim-job")
            .expect("attempt"),
        u32::MAX
    );

    let prepared_tweet_row_id = database
        .insert_tweet("126", "https://x.com/a/status/126", "post", "", "now")
        .expect("prepared tweet");
    database
        .create_archive_job_with_optional_recovery_contract(
            "prepared-claim-job",
            prepared_tweet_row_id,
            1,
            "prepared-claim-request",
            "{}",
            None,
            "now",
        )
        .expect("prepared job");
    assert_eq!(
        database
            .claim_archive_attempt(
                "prepared-claim-job",
                0,
                xarchive_core::JobState::Queued,
                xarchive_core::JobState::Validating,
                "now",
            )
            .expect("claim")
            .expect("attempt"),
        1
    );
    for state in [
        xarchive_core::JobState::MetadataReady,
        xarchive_core::JobState::Downloading,
    ] {
        database
            .transition_job("prepared-claim-job", state, "now")
            .expect("active state");
    }
    database
        .connection
        .execute(
            "INSERT INTO archive_recovery_journal (job_id, attempt_count, tweet_row_id, archive_directory, manifest_schema_version, manifest_json, manifest_sha256, telegram_intent_required, telegram_tweet_row_id, phase, created_at, updated_at) VALUES ('prepared-claim-job', 1, ?1, 'Tweets/126', 1, '{}', ?2, 0, NULL, 'PREPARED', 'now', 'now')",
            params![prepared_tweet_row_id, "a".repeat(64)],
        )
        .expect("residual V1 PREPARED journal");
    assert!(matches!(
        database.claim_archive_attempt(
            "prepared-claim-job",
            1,
            xarchive_core::JobState::Downloading,
            xarchive_core::JobState::Failed,
            "retry",
        ),
        Err(StorageError::InvalidState(_))
    ));
    assert!(
        database
            .archive_commit_started("prepared-claim-job")
            .expect("read-only V1 journal check")
    );
    assert_eq!(
        database
            .decide_archive_cancellation("prepared-claim-job", "cancel")
            .expect("cancel decision"),
        ArchiveCancellationDecision::CommitWins
    );
    assert_eq!(
        database
            .archive_attempt("prepared-claim-job")
            .expect("attempt"),
        1
    );
    assert_eq!(
        database.job_state("prepared-claim-job").expect("state"),
        xarchive_core::JobState::Downloading
    );
}
