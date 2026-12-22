//! `archive_recovery` — v2 finalization coverage.

use super::*;

#[test]
fn v2_journal_is_idempotent_strict_and_has_monotonic_phase_transitions() {
    let mut database = Database::open_in_memory().expect("database");
    let tweet_row_id = database
        .insert_tweet("123", "https://x.com/alice/status/123", "post", "", "now")
        .expect("tweet");
    database
        .create_archive_job_with_optional_recovery_contract(
            "job-1",
            tweet_row_id,
            2,
            "request-1",
            "{}",
            Some(ArchiveRecoveryContract::InternalRenameV2),
            "now",
        )
        .expect("job");
    database
        .begin_archive_attempt("job-1", "now")
        .expect("attempt");
    for state in [
        xarchive_core::JobState::Validating,
        xarchive_core::JobState::MetadataReady,
        xarchive_core::JobState::Downloading,
    ] {
        database
            .transition_job("job-1", state, "now")
            .expect("active job state");
    }
    let media = ArchiveRecoveryMediaFact {
        media_index: 1,
        relative_path: "final.jpg".into(),
        media_id: None,
        media_type: "photo".into(),
        mime_type: Some("image/jpeg".into()),
        size_bytes: 3,
        sha256: "a".repeat(64),
    };
    let manifest = ArchiveRecoveryManifestV2 {
        metadata_output: None,
        schema_version: 2,
        job_id: "job-1".into(),
        attempt_count: 1,
        tweet_row_id,
        tweet_id: "123".into(),
        archive_directory: "Tweets/123".into(),
        rename_phase: "PLANNED".into(),
        rename_plan: vec![ArchiveRenamePlan {
            source_path: "source.jpg".into(),
            temporary_path: ".xarchive-rename-01.tmp".into(),
            final_path: "final.jpg".into(),
            size_bytes: 3,
            sha256: "a".repeat(64),
        }],
        media: vec![media],
        telegram_tweet_row_id: None,
        export_json: true,
        export_text: true,
    };
    let metadata = test_candidate_metadata(
        "123",
        vec![xarchive_core::ArchiveMedia {
            index: 1,
            media_id: None,
            media_type: "photo".into(),
            file: "final.jpg".into(),
            mime_type: Some("image/jpeg".into()),
            size_bytes: 3,
            sha256: "a".repeat(64),
        }],
    );
    let first = database
        .prepare_archive_recovery_v2(&manifest, &metadata, "now")
        .expect("persist v2 manifest");
    assert_eq!(first.phase, ArchiveRecoveryPhase::Prepared);
    assert_eq!(
        database
            .prepare_archive_recovery_v2(&manifest, &metadata, "later")
            .expect("idempotent retry"),
        first
    );
    database
        .transition_archive_recovery_v2("job-1", "PLANNED", "TEMPORARY", "t1")
        .expect("temporary phase");
    database
        .transition_archive_recovery_v2("job-1", "TEMPORARY", "FINAL", "t2")
        .expect("final phase");
    database
        .transition_archive_recovery_v2("job-1", "FINAL", "COMMITTED", "t3")
        .expect("commit phase");
    let committed = database
        .archive_recovery_manifest_v2("job-1")
        .expect("read record")
        .expect("record");
    assert_eq!(committed.phase, ArchiveRecoveryPhase::Committed);
    assert!(
        database
            .transition_archive_recovery_v2("job-1", "PLANNED", "TEMPORARY", "t4")
            .is_err()
    );
    let mut conflicting = manifest;
    conflicting.rename_plan[0].final_path = "other.jpg".into();
    conflicting.media[0].relative_path = "other.jpg".into();
    assert!(
        database
            .prepare_archive_recovery_v2(&conflicting, &metadata, "later")
            .is_err()
    );
}

#[test]
fn v2_finalization_commits_tweet_media_job_intent_and_journal_atomically() {
    let mut database = Database::open_in_memory().expect("database");
    let tweet_row_id = database
        .insert_tweet("123", "https://x.com/a/status/123", "post", "", "t0")
        .expect("tweet");
    database
        .create_archive_job_with_optional_recovery_contract(
            "job-1",
            tweet_row_id,
            1,
            "request-1",
            "{}",
            Some(ArchiveRecoveryContract::InternalRenameV2),
            "t0",
        )
        .expect("job");
    let attempt = database
        .begin_archive_attempt("job-1", "t1")
        .expect("attempt");
    for state in [
        xarchive_core::JobState::Validating,
        xarchive_core::JobState::MetadataReady,
        xarchive_core::JobState::Downloading,
    ] {
        database
            .transition_job("job-1", state, "t1")
            .expect("active job state");
    }
    let media = xarchive_core::ArchiveMedia {
        index: 1,
        media_id: Some("media-1".into()),
        media_type: "photo".into(),
        file: "final.jpg".into(),
        mime_type: Some("image/jpeg".into()),
        size_bytes: 7,
        sha256: "a".repeat(64),
    };
    let metadata = xarchive_core::ArchiveMetadata {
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
        text: "text".into(),
        media: vec![media],
        archived_at: "t2".into(),
        reply_to: None,
        quoted_tweet: None,
    };
    let manifest = ArchiveRecoveryManifestV2 {
        metadata_output: None,
        schema_version: 2,
        job_id: "job-1".into(),
        attempt_count: attempt,
        tweet_row_id,
        tweet_id: "123".into(),
        archive_directory: "Tweets/123".into(),
        rename_phase: "PLANNED".into(),
        rename_plan: vec![ArchiveRenamePlan {
            source_path: "source.jpg".into(),
            temporary_path: ".xarchive-rename-00.tmp".into(),
            final_path: "final.jpg".into(),
            size_bytes: 7,
            sha256: "a".repeat(64),
        }],
        media: vec![ArchiveRecoveryMediaFact {
            media_index: 1,
            relative_path: "final.jpg".into(),
            media_id: Some("media-1".into()),
            media_type: "photo".into(),
            mime_type: Some("image/jpeg".into()),
            size_bytes: 7,
            sha256: "a".repeat(64),
        }],
        telegram_tweet_row_id: None,
        export_json: true,
        export_text: true,
    };
    let candidate = test_candidate_metadata(
        "123",
        vec![xarchive_core::ArchiveMedia {
            index: 1,
            media_id: Some("media-1".into()),
            media_type: "photo".into(),
            file: "final.jpg".into(),
            mime_type: Some("image/jpeg".into()),
            size_bytes: 7,
            sha256: "a".repeat(64),
        }],
    );
    database
        .prepare_archive_recovery_v2(&manifest, &candidate, "t1")
        .expect("prepare");
    database
        .transition_archive_recovery_v2("job-1", "PLANNED", "TEMPORARY", "t2")
        .expect("temporary");
    database
        .transition_archive_recovery_v2("job-1", "TEMPORARY", "FINAL", "t2")
        .expect("final");
    database
        .finalize_archive_recovery_v2("job-1", attempt, tweet_row_id, &metadata, &manifest, "t3")
        .expect("atomic finalization");

    let record = database
        .archive_recovery_manifest_v2("job-1")
        .expect("journal")
        .expect("record");
    assert_eq!(record.phase, ArchiveRecoveryPhase::Committed);
    assert_eq!(
        database.job_state("job-1").expect("job state"),
        xarchive_core::JobState::Downloaded
    );
    let facts = database
        .tweet_archive_facts("123")
        .expect("facts")
        .expect("archive facts");
    assert_eq!(facts.archive_directory, "Tweets/123");
    assert_eq!(facts.media[0].relative_path, "final.jpg");
}

#[test]
fn v2_finalization_rejects_stale_attempt_and_rolls_back_archive_facts() {
    let mut database = Database::open_in_memory().expect("database");
    let tweet_row_id = database
        .insert_tweet("123", "https://x.com/a/status/123", "post", "", "t0")
        .expect("tweet");
    database
        .create_archive_job_with_optional_recovery_contract(
            "job-1",
            tweet_row_id,
            1,
            "request-1",
            "{}",
            Some(ArchiveRecoveryContract::InternalRenameV2),
            "t0",
        )
        .expect("job");
    let attempt = database
        .begin_archive_attempt("job-1", "t1")
        .expect("attempt");
    for state in [
        xarchive_core::JobState::Validating,
        xarchive_core::JobState::MetadataReady,
        xarchive_core::JobState::Downloading,
    ] {
        database
            .transition_job("job-1", state, "t1")
            .expect("active state");
    }
    let media = xarchive_core::ArchiveMedia {
        index: 1,
        media_id: None,
        media_type: "photo".into(),
        file: "final.jpg".into(),
        mime_type: None,
        size_bytes: 1,
        sha256: "a".repeat(64),
    };
    let metadata = xarchive_core::ArchiveMetadata {
        schema_version: 1,
        tweet_id: "123".into(),
        url: "https://x.com/a/status/123".into(),
        tweet_type: "post".into(),
        author: xarchive_core::ArchiveAuthor {
            user_id: None,
            username: None,
            display_name: None,
        },
        created_at: None,
        text: "new".into(),
        media: vec![media],
        archived_at: "t2".into(),
        reply_to: None,
        quoted_tweet: None,
    };
    let manifest = ArchiveRecoveryManifestV2 {
        metadata_output: None,
        schema_version: 2,
        job_id: "job-1".into(),
        attempt_count: attempt,
        tweet_row_id,
        tweet_id: "123".into(),
        archive_directory: "Tweets/123".into(),
        rename_phase: "PLANNED".into(),
        rename_plan: vec![ArchiveRenamePlan {
            source_path: "source.jpg".into(),
            temporary_path: ".temp.jpg".into(),
            final_path: "final.jpg".into(),
            size_bytes: 1,
            sha256: "a".repeat(64),
        }],
        media: vec![ArchiveRecoveryMediaFact {
            media_index: 1,
            relative_path: "final.jpg".into(),
            media_id: None,
            media_type: "photo".into(),
            mime_type: None,
            size_bytes: 1,
            sha256: "a".repeat(64),
        }],
        telegram_tweet_row_id: None,
        export_json: true,
        export_text: true,
    };
    let candidate = test_candidate_metadata(
        "123",
        vec![xarchive_core::ArchiveMedia {
            index: 1,
            media_id: None,
            media_type: "photo".into(),
            file: "final.jpg".into(),
            mime_type: None,
            size_bytes: 1,
            sha256: "a".repeat(64),
        }],
    );
    database
        .prepare_archive_recovery_v2(&manifest, &candidate, "t1")
        .expect("prepare");
    database
        .transition_archive_recovery_v2("job-1", "PLANNED", "TEMPORARY", "t2")
        .expect("temporary");
    database
        .transition_archive_recovery_v2("job-1", "TEMPORARY", "FINAL", "t2")
        .expect("final");

    // Simulate a competing retry after journal preparation. The stale
    // attempt must not leave Tweet/media changes or commit the journal.
    database
        .execute_batch("UPDATE jobs SET attempt_count = attempt_count + 1 WHERE id = 'job-1'")
        .expect("advance attempt");
    assert!(
        database
            .finalize_archive_recovery_v2(
                "job-1",
                attempt,
                tweet_row_id,
                &metadata,
                &manifest,
                "t3",
            )
            .is_err()
    );
    assert_eq!(database.tweet_archive_facts("123").expect("facts"), None);
    let phase: String = database
        .connection
        .query_row(
            "SELECT phase FROM archive_recovery_v2 WHERE job_id = 'job-1'",
            [],
            |row| row.get(0),
        )
        .expect("journal phase");
    assert_eq!(phase, "PREPARED");
}
