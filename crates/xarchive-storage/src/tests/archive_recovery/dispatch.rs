//! `archive_recovery` — dispatch coverage.

use super::*;

#[test]
fn startup_dispatch_classifies_legacy_retired_v1_and_unknown_contracts() {
    let database = Database::open_in_memory().expect("database");
    let tweet_row_id = database
        .insert_tweet("123", "https://x.com/a/status/123", "post", "", "now")
        .expect("tweet");
    database
        .create_archive_job_with_optional_recovery_contract(
            "legacy",
            tweet_row_id,
            1,
            "legacy-request",
            "{}",
            None,
            "now",
        )
        .expect("legacy job");
    assert_eq!(
        database
            .startup_recovery_dispatch("legacy")
            .expect("legacy"),
        ArchiveRecoveryDispatch::Legacy
    );

    let v1_tweet_row_id = database
        .insert_tweet("124", "https://x.com/a/status/124", "post", "", "now")
        .expect("v1 tweet");
    database
        .create_archive_job_with_optional_recovery_contract(
            "v1",
            v1_tweet_row_id,
            1,
            "v1-request",
            "{}",
            None,
            "now",
        )
        .expect("v1 job");
    database
        .connection
        .execute(
            "UPDATE jobs SET recovery_contract_version = 1 WHERE id = 'v1'",
            [],
        )
        .expect("retired v1 contract");
    assert_eq!(
        database.startup_recovery_dispatch("v1").unwrap(),
        ArchiveRecoveryDispatch::RetiredV1,
        "contract version 1 must be classified as RetiredV1"
    );

    let orphan_tweet_row_id = database
        .insert_tweet("125", "https://x.com/a/status/125", "post", "", "now")
        .expect("orphan tweet");
    database
        .create_archive_job_with_optional_recovery_contract(
            "orphan-v1",
            orphan_tweet_row_id,
            1,
            "orphan-v1-request",
            "{}",
            None,
            "now",
        )
        .expect("orphan job");
    database
        .connection
        .execute(
            "INSERT INTO archive_recovery_journal (job_id, attempt_count, tweet_row_id, archive_directory, manifest_schema_version, manifest_json, manifest_sha256, telegram_intent_required, telegram_tweet_row_id, phase, created_at, updated_at) VALUES ('orphan-v1', 1, ?1, 'Tweets/125', 1, '{}', ?2, 0, NULL, 'PREPARED', 'now', 'now')",
            params![orphan_tweet_row_id, "a".repeat(64)],
        )
        .expect("residual v1 journal");
    assert_eq!(
        database
            .startup_recovery_dispatch("orphan-v1")
            .expect("orphan dispatch"),
        ArchiveRecoveryDispatch::RetiredV1,
        "residual V1 journal row without contract must fail closed as RetiredV1"
    );

    let changed = database
        .connection
        .execute(
            "UPDATE jobs SET recovery_contract_version = 99 WHERE id = 'legacy'",
            [],
        )
        .expect("future version");
    assert_eq!(changed, 1, "future contract fixture must be updated");
    assert_eq!(
        database
            .startup_recovery_dispatch("legacy")
            .expect("future dispatch"),
        ArchiveRecoveryDispatch::Unknown(99)
    );
}
