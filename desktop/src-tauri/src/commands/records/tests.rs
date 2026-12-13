use super::configuration_exchange::*;
use super::export::{serialize_batch_record_export, serialize_record_export};
use super::import_document::*;
use super::import_evidence::verify_accepted_media_evidence;
use super::record_exchange::*;
use crate::executor::CancellationToken;
use sha2::{Digest, Sha256};
use std::sync::Mutex;
#[cfg(windows)]
use std::time::Duration;
use xarchive_core::DownloadRecord;
use xarchive_storage::Database;
use xarchive_storage::record_evidence::RecordEvidenceVerdict;
use xarchive_storage::record_import::{AcceptedRecord, RecordImportOutcome};
use xarchive_workflow::maintenance::WorkspaceGuard;

#[cfg(test)]
mod record_import_acceptance_tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn record_wait_distinguishes_cancel_timeout_and_io() {
        let root = std::env::temp_dir().join(format!(
            "tw2tg-f3-wait-{}-{}",
            std::process::id(),
            crate::runtime::timestamp_marker()
        ));
        std::fs::create_dir(&root).unwrap();
        let locks = root.join("locks");
        std::fs::create_dir(&locks).unwrap();
        let active = WorkspaceGuard::try_enter(&locks).unwrap();
        let token = CancellationToken::new();
        let error = record_import_wait(&locks, &token, Duration::from_millis(30)).unwrap_err();
        assert_eq!(
            error,
            "record import timed out waiting for workspace maintenance"
        );
        token.cancel();
        let error = record_import_wait(&locks, &token, Duration::from_secs(1)).unwrap_err();
        assert_eq!(
            error,
            "record import cancelled while waiting for workspace maintenance"
        );
        let invalid = root.join("file");
        std::fs::write(&invalid, b"").unwrap();
        let error = record_import_wait(&invalid, &token, Duration::from_secs(1)).unwrap_err();
        assert!(
            error.contains("workspace maintenance unavailable"),
            "{error}"
        );
        drop(active);
        drop(WorkspaceGuard::try_enter(&locks).unwrap());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn cancellation_command_signals_waiter_and_drop_clears_registration() {
        let token = CancellationToken::new();
        *RECORD_IMPORT_CANCELLATION.lock().unwrap() = Some(token.clone());
        let registration = RecordImportWait;
        cancel_record_import().unwrap();
        assert!(token.is_cancelled());
        drop(registration);
        assert!(RECORD_IMPORT_CANCELLATION.lock().unwrap().is_none());
    }

    #[test]
    fn production_parser_accepts_both_formats_and_refuses_unversioned_input() {
        let document = xarchive_core::DownloadRecordsDocument::new(vec![]);
        for raw in [document.to_json().unwrap(), document.to_yaml().unwrap()] {
            assert!(
                RecordImportDocument::parse(&raw)
                    .unwrap()
                    .records()
                    .is_empty()
            );
        }
        let archive = xarchive_core::ArchiveRecordsDocument::new(vec![]);
        for raw in [archive.to_json().unwrap(), archive.to_yaml().unwrap()] {
            assert!(matches!(
                RecordImportDocument::parse(&raw),
                Ok(RecordImportDocument::Archive(_))
            ));
        }
        for raw in [
            "[]",
            r#"{"schema_version":99,"kind":"tw2tg.download-records","records":[]}"#,
            r#"{"schema_version":1,"kind":"tw2tg.download-records","records":[],"token":"secret"}"#,
        ] {
            assert!(RecordImportDocument::parse(raw).is_err());
        }
    }

    #[test]
    fn batch_exports_all_available_records_in_both_formats() {
        let database = Database::open_in_memory().unwrap();
        let settings = xarchive_storage::BatchOutputSettings::default();
        database
            .create_account_batch(xarchive_storage::CreateAccountBatch {
                id: "exchange-batch",
                username: "alice",
                profile_url: "https://x.test/alice",
                browser: None,
                profile: None,
                filters_json: "{}",
                output_settings: &settings,
                downloader_arguments_json: "{}",
            })
            .unwrap();
        let records: Vec<DownloadRecord> = ["951", "952"]
            .into_iter()
            .map(|id| {
                serde_json::from_value(serde_json::json!({
            "account_handle": "collector", "metadata": {
                "schema_version": 1, "tweet_id": id, "url": format!("https://x.test/i/status/{id}"),
                "tweet_type": "original", "author": {"username": "alice"},
                "text": "batch", "archived_at": "2026-10-18T00:00:00Z", "media": []
            }
        })).unwrap()
            })
            .collect();
        database
            .import_accepted_records(
                &records,
                &[AcceptedRecord { index: 0 }, AcceptedRecord { index: 1 }],
                "now",
                "/archive",
            )
            .unwrap();
        let candidates: Vec<_> = ["951", "952", "953"]
            .into_iter()
            .map(|id| xarchive_storage::NewBatchCandidate {
                tweet_id: id.into(),
                url: format!("https://x.test/i/status/{id}"),
                created_at: None,
                tweet_type: "original".into(),
                is_repost: false,
                has_media: false,
                media_count: 0,
                user_id: None,
                username: Some("alice".into()),
                state: "DONE".into(),
                skip_reason: None,
            })
            .collect();
        database
            .insert_batch_candidates("exchange-batch", &candidates)
            .unwrap();
        let json =
            serialize_batch_record_export(&database, "exchange-batch", "json", None, None).unwrap();
        let yaml =
            serialize_batch_record_export(&database, "exchange-batch", "yaml", None, None).unwrap();
        assert_eq!(
            xarchive_core::DownloadRecordsDocument::from_json(&json)
                .unwrap()
                .records,
            records
        );
        assert_eq!(
            xarchive_core::DownloadRecordsDocument::from_yaml(&yaml)
                .unwrap()
                .records,
            records
        );
        assert!(serialize_batch_record_export(&database, "missing", "json", None, None).is_err());
        assert!(
            serialize_batch_record_export(
                &database,
                "exchange-batch",
                "json",
                Some("invalid"),
                None
            )
            .is_err()
        );
        let root = std::env::temp_dir().join(format!("tw2tg-batch-export-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let archives: Vec<_> = records
            .iter()
            .map(|record| xarchive_core::ArchiveRecord {
                account_handle: record.account_handle.clone(),
                metadata: record.metadata.clone(),
                final_path: ".".into(),
            })
            .collect();
        database
            .import_accepted_archive_records(
                &archives,
                &[AcceptedRecord { index: 0 }, AcceptedRecord { index: 1 }],
                "now",
                &root,
            )
            .unwrap();
        let root_string = root.to_str().unwrap();
        for format in ["json", "yaml"] {
            let raw = serialize_batch_record_export(
                &database,
                "exchange-batch",
                format,
                Some("archive"),
                Some(root_string),
            )
            .unwrap();
            let parsed = if format == "json" {
                xarchive_core::ArchiveRecordsDocument::from_json(&raw)
            } else {
                xarchive_core::ArchiveRecordsDocument::from_yaml(&raw)
            }
            .unwrap();
            assert_eq!(parsed.records, archives);
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn archive_parser_uses_final_directory_and_rechecks_changed_media() {
        let root =
            std::env::temp_dir().join(format!("record-archive-command-{}", std::process::id()));
        std::fs::create_dir_all(root.join("Tweets/901")).unwrap();
        std::fs::write(root.join("Tweets/901/a.bin"), b"original").unwrap();
        let record: xarchive_core::ArchiveRecord = serde_json::from_value(serde_json::json!({
            "account_handle": "collector", "final_path": "Tweets/901",
            "metadata": {
                "schema_version": 1, "tweet_id": "901", "url": "https://x.test/i/status/901",
                "tweet_type": "original", "author": {"user_id": "1", "username": "alice"},
                "text": "one", "archived_at": "2026-10-18T00:00:00Z",
                "media": [{"index": 1, "media_type": "photo", "file": "a.bin",
                    "size_bytes": 8, "sha256": xarchive_core::encode_hex_lower(&Sha256::digest(b"original"))}]
            }
        }))
        .unwrap();
        let document = xarchive_core::ArchiveRecordsDocument::new(vec![record]);
        let database = Database::open_in_memory().unwrap();
        for raw in [document.to_json().unwrap(), document.to_yaml().unwrap()] {
            let parsed = RecordImportDocument::parse(&raw).unwrap();
            assert_eq!(parsed.evidence(&root), vec![RecordEvidenceVerdict::Accept]);
            let RecordImportDocument::Archive(parsed) = parsed else {
                panic!("kind lost")
            };
            database
                .import_accepted_archive_records(
                    &parsed.records,
                    &[AcceptedRecord { index: 0 }],
                    "now",
                    &root,
                )
                .unwrap();
        }
        assert_eq!(
            database
                .exchange_account_handle(xarchive_core::ARCHIVE_RECORDS_KIND, "901")
                .unwrap()
                .as_deref(),
            Some("collector")
        );
        std::fs::write(root.join("Tweets/901/a.bin"), b"modified").unwrap();
        assert!(matches!(
            RecordImportDocument::parse(&document.to_json().unwrap())
                .unwrap()
                .evidence(&root)
                .as_slice(),
            [RecordEvidenceVerdict::Preserve { .. }]
        ));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn root_and_input_revision_changes_invalidate_preview() {
        let root = std::env::temp_dir().join(format!("record-root-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let canonical = record_import_root(root.to_str().unwrap()).unwrap();
        let old = record_import_revision("first", &canonical);
        assert_ne!(old, record_import_revision("second", &canonical));
        assert!(record_import_root("").is_err());
        let moved = root.with_extension("old");
        std::fs::rename(&root, &moved).unwrap();
        std::fs::create_dir(&root).unwrap();
        #[cfg(any(unix, windows))]
        assert_ne!(old, record_import_revision("first", &canonical));
        std::fs::remove_dir(root).unwrap();
        std::fs::remove_dir(moved).unwrap();
    }

    #[test]
    fn changed_media_rejects_the_whole_selection() {
        let root = std::env::temp_dir().join(format!("record-import-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("media.bin");
        std::fs::write(&path, b"original").unwrap();
        let record: DownloadRecord = serde_json::from_value(serde_json::json!({
            "account_handle": "alice",
            "metadata": {
                "schema_version": 1, "tweet_id": "101", "url": "https://x.test/i/status/101",
                "tweet_type": "original", "author": {"user_id": "1", "username": "alice"},
                "text": "one", "archived_at": "2026-10-18T00:00:00Z",
                "media": [{"index": 1, "media_type": "photo", "file": "media.bin",
                    "size_bytes": 8, "sha256": xarchive_core::encode_hex_lower(&Sha256::digest(b"original"))}]
            }
        }))
        .unwrap();
        let records = vec![record.clone(), record];
        let raw = serde_json::to_string(&records[0].metadata).unwrap();
        let json = serialize_record_export(&raw, "json").unwrap();
        let yaml = serialize_record_export(&raw, "yaml").unwrap();
        assert_eq!(
            RecordImportDocument::parse(&json).unwrap().records(),
            RecordImportDocument::parse(&yaml).unwrap().records()
        );
        assert!(serialize_record_export(&raw, "zip").is_err());
        let mut private = records[0].metadata.clone();
        private.url = "https://user:password@example.test/?token=private".into();
        assert!(
            serialize_record_export(&serde_json::to_string(&private).unwrap(), "json").is_err()
        );
        private.url = records[0].metadata.url.clone();
        private.media[0].file = "/source/private/file.jpg".into();
        assert!(
            serialize_record_export(&serde_json::to_string(&private).unwrap(), "yaml").is_err()
        );
        let database = Database::open_in_memory().unwrap();
        let one = [AcceptedRecord { index: 0 }];
        let imported = RecordImportDocument::parse(&json).unwrap().records();
        database
            .import_accepted_records(&imported, &one, "now", root.to_str().unwrap())
            .unwrap();
        let imported_yaml = RecordImportDocument::parse(&yaml).unwrap().records();
        assert_eq!(
            database
                .import_accepted_records(&imported_yaml, &one, "later", root.to_str().unwrap())
                .unwrap(),
            RecordImportOutcome::Committed {
                accepted: 0,
                identical: 1
            }
        );
        let selected = [AcceptedRecord { index: 0 }, AcceptedRecord { index: 1 }];
        let root_str = root.to_str().unwrap();
        assert!(verify_accepted_media_evidence(&records, &selected, root_str).is_ok());
        assert!(
            verify_accepted_media_evidence(&records, &[selected[0], selected[0]], root_str)
                .unwrap_err()
                .contains("duplicate")
        );
        std::fs::write(&path, b"modified").unwrap();
        assert!(verify_accepted_media_evidence(&records, &selected, root_str).is_err());
        std::fs::remove_file(&path).unwrap();
        assert!(verify_accepted_media_evidence(&records, &selected, root_str).is_err());
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("/etc/passwd", &path).unwrap();
            assert!(
                verify_accepted_media_evidence(&records, &selected, root_str)
                    .unwrap_err()
                    .contains("symlink")
            );
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn invalid_selections_fail_before_import() {
        assert!(verify_accepted_media_evidence(&[], &[], "/archive").is_err());
        assert!(
            verify_accepted_media_evidence(&[], &[AcceptedRecord { index: 0 }], "/archive")
                .unwrap_err()
                .contains("out of range")
        );
    }

    #[test]
    fn outcomes_have_flat_serialized_shapes() {
        let cases = [
            RecordImportOutcome::Committed {
                accepted: 2,
                identical: 1,
            },
            RecordImportOutcome::Conflicts {
                identities: vec!["alice / 1".into()],
            },
            RecordImportOutcome::RolledBack {
                failures: vec![xarchive_storage::record_import::RecordImportCommitFailure {
                    index: 3,
                    reason: "failed".into(),
                }],
            },
        ];
        for (outcome, status) in cases
            .into_iter()
            .zip(["Committed", "Conflicts", "RolledBack"])
        {
            let value = serde_json::to_value(RecordImportOutcomeResponse::from(outcome)).unwrap();
            assert_eq!(value["status"], status);
            assert!(value["accepted"].is_number());
            assert!(value["identical"].is_number());
            assert!(value["identities"].is_array());
            assert!(value["failures"].is_array());
        }
    }
}
#[cfg(test)]
mod configuration_exchange_cancellation_tests {
    use super::*;

    /// The cancellation slot is process-global, so tests that install a token
    /// must not interleave. Without this ordering, one test's `Drop` clears
    /// another test's token and a passing run becomes a scheduling accident.
    static EXCHANGE_SLOT_TEST_ORDER: Mutex<()> = Mutex::new(());

    fn hold_slot(token: &CancellationToken) -> std::sync::MutexGuard<'static, ()> {
        let order = EXCHANGE_SLOT_TEST_ORDER
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let mut active = CONFIGURATION_EXCHANGE_CANCELLATION
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        assert!(
            active.is_none(),
            "a previous test leaked the in-flight cancellation slot"
        );
        *active = Some(token.clone());
        drop(active);
        order
    }

    /// The apply wait must be interruptible by the registered cancel command.
    /// This drives the real static token that `apply_configuration_exchange`
    /// installs, so a regression that stops forwarding cancellation fails here.
    #[test]
    fn cancel_command_interrupts_an_in_flight_configuration_exchange() {
        let token = CancellationToken::new();
        let _order = hold_slot(&token);
        let wait = ConfigurationExchangeWait;
        assert!(!token.is_cancelled());
        cancel_configuration_exchange().expect("cancel command");
        assert!(
            token.is_cancelled(),
            "the cancel command must flip the in-flight token"
        );
        drop(wait);
        assert!(
            CONFIGURATION_EXCHANGE_CANCELLATION
                .lock()
                .unwrap()
                .is_none(),
            "dropping the wait marker must clear the in-flight slot"
        );
    }

    /// Cancellation must actually reach a blocked apply. `apply` is an `async`
    /// command whose blocking drain runs on a `spawn_blocking` worker, so a
    /// cancel delivered from another thread must be observed by that wait
    /// instead of being queued behind it. This test holds the workspace
    /// admission lock, starts a drain that can only finish by cancellation, and
    /// asserts the cancel path unblocks it.
    #[cfg(any(target_os = "linux", windows))]
    #[test]
    fn cancel_command_reaches_a_blocked_maintenance_drain() {
        let token = CancellationToken::new();
        let _order = hold_slot(&token);
        let root = std::env::temp_dir().join(format!(
            "tw2tg-f2-drain-cancel-{}-{}",
            std::process::id(),
            crate::runtime::timestamp_marker()
        ));
        let locks = root.join("locks");
        std::fs::create_dir_all(&locks).unwrap();
        // An active reader keeps `drain` blocked, exactly like a running writer.
        let active_reader = WorkspaceGuard::try_enter(&locks).expect("active reader");
        let _wait = ConfigurationExchangeWait;

        let wait_token = token.clone();
        let lock_dir = locks.clone();
        let drain = std::thread::spawn(move || {
            exchange_apply_wait(&lock_dir, &wait_token, CONFIGURATION_EXCHANGE_WAIT)
        });
        // Give the drain time to actually block on the contended lock.
        std::thread::sleep(std::time::Duration::from_millis(100));
        assert!(
            !drain.is_finished(),
            "the drain must be blocked while an active reader holds the workspace"
        );
        cancel_configuration_exchange().expect("cancel command");
        let error = drain
            .join()
            .expect("drain thread")
            .expect_err("a cancelled drain must not report maintenance ownership");
        // A cancelled wait must not be presented to the user as a lock failure.
        assert!(
            error.contains("cancelled"),
            "the cancelled wait must be classified as cancellation: {error}"
        );
        assert!(
            !error.contains("workspace maintenance unavailable"),
            "a cancel is not a maintenance failure: {error}"
        );

        drop(active_reader);
        // Admission must be open again: cancellation dropped every descriptor.
        WorkspaceGuard::try_enter(&locks).expect("admission reopened after cancel");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(any(target_os = "linux", windows))]
    #[test]
    fn maintenance_wait_distinguishes_timeout_from_io_failure() {
        use std::time::Duration;

        let root = std::env::temp_dir().join(format!(
            "tw2tg-f2-timeout-{}-{}",
            std::process::id(),
            crate::runtime::timestamp_marker()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let locks = root.join("locks");
        std::fs::create_dir(&locks).unwrap();
        let active = WorkspaceGuard::try_enter(&locks).unwrap();
        let token = CancellationToken::new();
        let timeout = Duration::from_millis(30);
        let error = exchange_apply_wait(&locks, &token, timeout).unwrap_err();
        assert!(error.contains("timed out"), "{error}");
        assert!(!error.contains("cancelled"), "{error}");
        drop(active);
        drop(WorkspaceGuard::try_enter(&locks).unwrap());

        let invalid_lock_dir = root.join("regular-file");
        std::fs::write(&invalid_lock_dir, b"").unwrap();
        let error = exchange_apply_wait(&invalid_lock_dir, &token, timeout).unwrap_err();
        assert!(
            error.contains("workspace maintenance unavailable"),
            "{error}"
        );
        assert!(!error.contains("timed out"), "{error}");
        std::fs::remove_dir_all(root).unwrap();
    }

    /// Production apply flow, through the same two functions the command calls:
    /// wait for maintenance, then persist under the commit-acceptance check.
    /// The earlier stage had no test at this level — a token flip and a direct
    /// `persist_preview` call are not evidence that an apply refuses to write.
    #[cfg(any(target_os = "linux", windows))]
    #[test]
    fn apply_flow_cancelled_after_the_wait_writes_nothing_and_still_applies_later() {
        let token = CancellationToken::new();
        let _order = hold_slot(&token);
        let _wait = ConfigurationExchangeWait;
        let root = std::env::temp_dir().join(format!(
            "tw2tg-f2-flow-{}-{}",
            std::process::id(),
            crate::runtime::timestamp_marker()
        ));
        let paths = crate::portable::PortablePaths::from_root(root.clone());
        std::fs::create_dir_all(&paths.config_dir).unwrap();
        let locks = paths.config_dir.join("locks");
        std::fs::create_dir_all(&locks).unwrap();
        let document = crate::config::ConfigurationExchange::parse(
            r#"{"schema_version":1,"kind":"tw2tg.configuration","settings":{"log_max_files":11}}"#,
        )
        .unwrap();
        let mut local = crate::config::AppConfig::default();
        // The preview revision binds the document and the durable bytes, so the
        // value for a missing file has to come from `preview`.
        let missing_revision = document
            .preview(&local, &paths.root, None)
            .unwrap()
            .revision;

        // Uncontended wait succeeds; the cancel then arrives before the commit
        // acceptance point, which is precisely the window nothing tested.
        let maintenance = exchange_apply_wait(&locks, &token, CONFIGURATION_EXCHANGE_WAIT)
            .expect("uncontended wait");
        cancel_configuration_exchange().expect("cancel command");
        let error = match exchange_apply_persist(
            &document,
            &missing_revision,
            &mut local,
            &paths,
            &maintenance,
            &token,
        ) {
            Ok(_) => panic!("a cancel before the write must refuse it"),
            Err(error) => error,
        };
        assert!(
            error.contains("cancelled before writing"),
            "unexpected error: {error}"
        );
        assert!(
            !paths.config_file.exists(),
            "a cancelled apply must not create the durable configuration"
        );
        assert_eq!(
            local.logging.max_files,
            crate::config::AppConfig::default().logging.max_files,
            "a cancelled apply must not mutate the runtime configuration"
        );
        drop(maintenance);

        // The same document still applies once nothing is cancelled.
        let fresh = CancellationToken::new();
        {
            let mut active = CONFIGURATION_EXCHANGE_CANCELLATION.lock().unwrap();
            *active = Some(fresh.clone());
        }
        let maintenance =
            exchange_apply_wait(&locks, &fresh, CONFIGURATION_EXCHANGE_WAIT).expect("second wait");
        let preview = exchange_apply_persist(
            &document,
            &missing_revision,
            &mut local,
            &paths,
            &maintenance,
            &fresh,
        )
        .expect("an uncancelled apply must succeed");
        drop(maintenance);
        assert!(!preview.revision.is_empty());
        assert_eq!(local.logging.max_files, 11);
        assert!(paths.config_file.exists());

        // Replacing an existing configuration is the normal subsequent apply.
        let existing = std::fs::read(&paths.config_file).unwrap();
        let next = crate::config::ConfigurationExchange::parse(
            r#"{"schema_version":1,"kind":"tw2tg.configuration","settings":{"log_max_files":12}}"#,
        )
        .unwrap();
        let next_preview = next.preview(&local, &paths.root, Some(&existing)).unwrap();
        let maintenance = exchange_apply_wait(&locks, &fresh, CONFIGURATION_EXCHANGE_WAIT).unwrap();
        exchange_apply_persist(
            &next,
            &next_preview.revision,
            &mut local,
            &paths,
            &maintenance,
            &fresh,
        )
        .expect("existing configuration must be replaced");
        drop(maintenance);
        assert_eq!(local.logging.max_files, 12);
        let persisted: crate::config::AppConfig =
            serde_yaml::from_slice(&std::fs::read(&paths.config_file).unwrap()).unwrap();
        assert_eq!(persisted.logging.max_files, 12);

        std::fs::remove_dir_all(root).unwrap();
    }
}
