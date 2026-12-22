//! Manifest contracts, rename plans and verification for archive recovery.

use super::*;
use sha2::Digest;

#[test]
fn v2_rename_plan_rejects_path_escape_and_duplicate_temporary_names() {
    let fact = ArchiveRecoveryMediaFact {
        media_index: 1,
        relative_path: "final.jpg".into(),
        media_id: None,
        media_type: "photo".into(),
        mime_type: Some("image/jpeg".into()),
        size_bytes: 3,
        sha256: "a".repeat(64),
    };
    let base = ArchiveRecoveryManifestV2 {
        metadata_output: None,
        schema_version: 2,
        job_id: "job-1".into(),
        attempt_count: 1,
        tweet_row_id: 1,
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
        media: vec![fact],
        telegram_tweet_row_id: None,
        export_json: true,
        export_text: true,
    };
    base.validate().expect("valid v2 plan");
    let historical = serde_json::to_string(&base).unwrap();
    assert!(!historical.contains("metadata_output"));
    let restored: ArchiveRecoveryManifestV2 = serde_json::from_str(&historical).unwrap();
    assert_eq!(restored.digest().unwrap(), base.digest().unwrap());
    let mut d1 = base.clone();
    d1.export_text = false;
    d1.metadata_output = Some(MetadataExportSelection {
        schema_version: 4,
        export_json: true,
        export_yaml: false,
    });
    d1.validate().unwrap();
    let mut unsupported = d1.clone();
    unsupported.metadata_output.as_mut().unwrap().schema_version = 5;
    assert!(unsupported.validate().is_err());
    d1.export_text = true;
    assert!(d1.validate().is_err());
    let mut traversal = base.clone();
    traversal.rename_plan[0].temporary_path = "../outside".into();
    assert!(traversal.validate().is_err());
    let mut unchanged_name = base.clone();
    unchanged_name.rename_plan[0].source_path = "final.jpg".into();
    unchanged_name
        .validate()
        .expect("source and final may match via a distinct temporary path");
    let mut duplicate_temp = base.clone();
    duplicate_temp.rename_plan.push(ArchiveRenamePlan {
        source_path: "other.jpg".into(),
        temporary_path: ".xarchive-rename-01.tmp".into(),
        final_path: "other-final.jpg".into(),
        size_bytes: 3,
        sha256: "a".repeat(64),
    });
    duplicate_temp.media.push(ArchiveRecoveryMediaFact {
        media_index: 2,
        relative_path: "other-final.jpg".into(),
        media_id: None,
        media_type: "photo".into(),
        mime_type: Some("image/jpeg".into()),
        size_bytes: 3,
        sha256: "a".repeat(64),
    });
    assert!(duplicate_temp.validate().is_err());
    base.validate().expect("valid plan remains valid");
}
#[test]
fn v2_plan_rejects_cross_role_path_collisions_and_mismatched_media_facts() {
    let base = ArchiveRecoveryManifestV2 {
        metadata_output: None,
        schema_version: 2,
        job_id: "job-1".into(),
        attempt_count: 1,
        tweet_row_id: 1,
        tweet_id: "123".into(),
        archive_directory: "Tweets/123".into(),
        rename_phase: "PLANNED".into(),
        rename_plan: vec![ArchiveRenamePlan {
            source_path: "source.jpg".into(),
            temporary_path: ".tmp.jpg".into(),
            final_path: "final.jpg".into(),
            size_bytes: 3,
            sha256: "a".repeat(64),
        }],
        media: vec![ArchiveRecoveryMediaFact {
            media_index: 1,
            relative_path: "final.jpg".into(),
            media_id: None,
            media_type: "photo".into(),
            mime_type: Some("image/jpeg".into()),
            size_bytes: 3,
            sha256: "a".repeat(64),
        }],
        telegram_tweet_row_id: None,
        export_json: true,
        export_text: true,
    };
    base.validate().expect("valid plan");

    let mut temp_collides_with_source = base.clone();
    temp_collides_with_source.rename_plan[0].temporary_path = "final.jpg".into();
    assert!(temp_collides_with_source.validate().is_err());

    let mut media_mismatch = base;
    media_mismatch.media[0].sha256 = "b".repeat(64);
    assert!(media_mismatch.validate().is_err());

    let mut case_alias = ArchiveRecoveryManifestV2 {
        metadata_output: None,
        schema_version: 2,
        job_id: "job-2".into(),
        attempt_count: 1,
        tweet_row_id: 2,
        tweet_id: "456".into(),
        archive_directory: "Tweets/456".into(),
        rename_phase: "PLANNED".into(),
        rename_plan: vec![
            ArchiveRenamePlan {
                source_path: "source.jpg".into(),
                temporary_path: ".temp-1".into(),
                final_path: "final.jpg".into(),
                size_bytes: 3,
                sha256: "a".repeat(64),
            },
            ArchiveRenamePlan {
                source_path: "other.jpg".into(),
                temporary_path: ".temp-2".into(),
                final_path: "SOURCE.JPG".into(),
                size_bytes: 3,
                sha256: "a".repeat(64),
            },
        ],
        media: vec![
            ArchiveRecoveryMediaFact {
                media_index: 1,
                relative_path: "final.jpg".into(),
                media_id: None,
                media_type: "photo".into(),
                mime_type: Some("image/jpeg".into()),
                size_bytes: 3,
                sha256: "a".repeat(64),
            },
            ArchiveRecoveryMediaFact {
                media_index: 2,
                relative_path: "SOURCE.JPG".into(),
                media_id: None,
                media_type: "photo".into(),
                mime_type: Some("image/jpeg".into()),
                size_bytes: 3,
                sha256: "a".repeat(64),
            },
        ],
        telegram_tweet_row_id: None,
        export_json: true,
        export_text: true,
    };
    assert!(case_alias.validate().is_err());
    case_alias.rename_plan[1].final_path = "other-final.jpg".into();
    case_alias.media[1].relative_path = "other-final.jpg".into();
    case_alias
        .validate()
        .expect("disjoint rename endpoint identities validate");
}
#[test]
fn v2_journal_verification_requires_intact_attempt_bound_candidate() {
    let database = Database::open_in_memory().expect("database");
    let tweet_row_id = database
        .insert_tweet("123", "https://x.com/alice/status/123", "post", "", "now")
        .expect("tweet");
    database
        .create_archive_job_with_optional_recovery_contract(
            "job-1",
            tweet_row_id,
            1,
            "request-1",
            "{}",
            Some(ArchiveRecoveryContract::InternalRenameV2),
            "now",
        )
        .expect("job");
    let attempt = 1;
    database
        .connection
        .execute(
            "UPDATE jobs SET attempt_count = ?1, state = 'DOWNLOADING' WHERE id = 'job-1'",
            [attempt],
        )
        .expect("establish active attempt state");
    let media_fact = ArchiveRecoveryMediaFact {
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
        attempt_count: attempt,
        tweet_row_id,
        tweet_id: "123".into(),
        archive_directory: "Tweets/123".into(),
        rename_phase: "PLANNED".into(),
        rename_plan: vec![ArchiveRenamePlan {
            source_path: "source.jpg".into(),
            temporary_path: ".rename.tmp".into(),
            final_path: "final.jpg".into(),
            size_bytes: 3,
            sha256: "a".repeat(64),
        }],
        media: vec![media_fact],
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
            mime_type: Some("image/jpeg".into()),
            size_bytes: 3,
            sha256: "a".repeat(64),
        }],
    );
    database
        .prepare_archive_recovery_v2(&manifest, &candidate, "now")
        .expect("prepare");
    assert!(
        database
            .archive_recovery_manifest_v2("job-1")
            .expect("verify intact journal")
            .is_some()
    );

    database
        .connection
        .execute(
            "UPDATE archive_recovery_v2_candidate SET metadata_json = '{}'
                 WHERE job_id = 'job-1'",
            [],
        )
        .expect("corrupt candidate payload");
    assert!(database.archive_recovery_manifest_v2("job-1").is_err());

    database
        .connection
        .execute(
            "UPDATE archive_recovery_v2_candidate SET metadata_json = ?1,
                 metadata_sha256 = ?2 WHERE job_id = 'job-1'",
            rusqlite::params![
                serde_json::to_string(&candidate).expect("candidate JSON"),
                xarchive_core::encode_hex_lower(&sha2::Sha256::digest(
                    serde_json::to_string(&candidate)
                        .expect("candidate JSON")
                        .as_bytes(),
                ))
            ],
        )
        .expect("restore intact candidate");
    database
        .connection
        .execute(
            "UPDATE archive_recovery_v2_candidate SET attempt_count = attempt_count + 1
                 WHERE job_id = 'job-1'",
            [],
        )
        .expect("corrupt candidate attempt");
    assert!(database.archive_recovery_manifest_v2("job-1").is_err());

    database
        .connection
        .execute(
            "DELETE FROM archive_recovery_v2_candidate WHERE job_id = 'job-1'",
            [],
        )
        .expect("remove candidate");
    assert!(database.archive_recovery_manifest_v2("job-1").is_err());
}
#[test]
fn retired_v1_and_unsupported_recovery_contracts_fail_closed_without_export_fallback() {
    for (version, expected) in [
        (1, "ARCHIVE_RECOVERY_V1_RETIRED"),
        (99, "unsupported archive recovery contract"),
    ] {
        let root = std::env::temp_dir().join(format!(
            "xarchive-recovery-contract-{version}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let mut database = Database::open_in_memory().expect("database");
        let tweet_row_id = database
            .insert_tweet("123", "https://x.com/a/status/123", "post", "", "now")
            .expect("tweet");
        database
            .create_archive_job_with_optional_recovery_contract(
                "job-1",
                tweet_row_id,
                2,
                "request-1",
                "{}",
                None,
                "now",
            )
            .expect("job");
        database
            .begin_archive_attempt("job-1", "now")
            .expect("attempt");
        database
            .connection
            .execute(
                "UPDATE jobs SET recovery_contract_version = ?1 WHERE id = 'job-1'",
                [version],
            )
            .expect("install contract version");

        let files = crate::FileStore::new(&root).expect("files");
        let staging = files.staging_dir("job-1").expect("staging");
        std::fs::write(staging.join("tweet.json"), b"{}")
            .expect("legacy export exists to prove it is not used");
        std::fs::write(staging.join("01.jpg"), b"abc").expect("media");
        let mut service = crate::ArchiveService::new(database, files);

        let error = service
            .recover_staging_archive("job-1", tweet_row_id, Path::new("Tweets/123"))
            .expect_err("contract must not recover through exported metadata");
        assert!(
            error.to_string().contains(expected),
            "version {version}: expected {expected:?}, got {error}"
        );
        assert_eq!(
            service
                .database
                .job_state("job-1")
                .expect("state unchanged"),
            xarchive_core::JobState::Queued
        );
        assert!(!root.join("Tweets/123").exists());
        assert!(staging.join("01.jpg").exists());
        let _ = std::fs::remove_dir_all(root);
    }
}
