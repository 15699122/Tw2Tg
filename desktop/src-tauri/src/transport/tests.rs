use super::*;
use xarchive_protocol::BrowserTweet;

#[cfg(test)]
mod adapter_tests {
    use super::*;
    use crate::executor::{InMemoryJobPersistence, JobExecutor};
    use xarchive_core::JobState;

    fn tweet(tweet_id: &str) -> BrowserTweet {
        BrowserTweet {
            tweet_id: tweet_id.to_owned(),
            url: format!("https://x.com/alice/status/{tweet_id}"),
            username: Some("alice".to_owned()),
            display_name: Some("Alice".to_owned()),
            text: Some("archive me".to_owned()),
            created_at: Some("2026-09-12T00:00:00Z".to_owned()),
            tweet_type: "post".to_owned(),
            reply_to: None,
            quoted_tweet: None,
            tags: Vec::new(),
        }
    }

    fn archive_adapter() -> (BrowserTransportAdapter, JobExecutor) {
        let executor = JobExecutor::new();
        let service = ArchiveApplicationService::new(&executor);
        (BrowserTransportAdapter::new(service), executor)
    }

    #[test]
    fn transport_preserves_request_id_on_archive_request() {
        let (transport, _executor) = archive_adapter();
        let mut persistence = InMemoryJobPersistence::default();

        let request = BrowserRequest::ArchiveRequest {
            protocol_version: PROTOCOL_VERSION,
            request_id: "browser-archive-1".to_owned(),
            tweet: tweet("123"),
        };

        let response = transport.handle_request(&mut persistence, request.clone());

        let BrowserResponse::ArchiveStatus {
            request_id,
            tweet_id,
            job_id,
            state,
            ..
        } = response
        else {
            panic!("expected archive_status response, got {response:?}");
        };

        assert_eq!(request_id, "browser-archive-1");
        assert_eq!(tweet_id, "123");
        // The job identity is derived from the real submission time, so the
        // timestamp is no longer a fixed production constant.
        let job_id = job_id.expect("expected a job id");
        assert!(
            job_id.starts_with("archive-123-"),
            "unexpected job id: {job_id}"
        );
        let timestamp = job_id
            .strip_prefix("archive-123-")
            .expect("job id carries the tweet id prefix");
        crate::clock::assert_canonical_timestamp(timestamp);
        assert_eq!(state, "QUEUED");
    }

    #[test]
    fn persisted_output_settings_are_used_by_default_browser_adapter() {
        let root = std::env::temp_dir().join(format!(
            "xarchive-transport-output-settings-{}-{}",
            std::process::id(),
            crate::runtime::timestamp_marker()
        ));
        std::fs::create_dir_all(&root).expect("test root");
        let database_path = root.join("archive.sqlite3");
        let database = xarchive_storage::Database::open(&database_path).expect("database");
        let settings = xarchive_storage::BatchOutputSettings {
            naming_mode: xarchive_storage::BatchNamingMode::Template,
            filename_template: "{username}_{tweet_id}".into(),
            export_json: false,
            export_text: true,
        };
        database
            .set_setting(
                "download.output_settings",
                &serde_json::to_string(&settings).expect("encode settings"),
                "now",
            )
            .expect("save settings");
        drop(database);

        let mut persistence = StorageJobPersistence::open(&database_path).expect("persistence");
        let executor = JobExecutor::new();
        let transport = BrowserTransportAdapter::with_database_path(
            ArchiveApplicationService::new(&executor),
            database_path.clone(),
        )
        .with_tool_compatibility(crate::executor::ToolCompatibility {
            aria2: None,
            gallery_dl: Some("1.28.5".into()),
        });
        let response = transport.handle_request(
            &mut persistence,
            BrowserRequest::ArchiveRequest {
                protocol_version: PROTOCOL_VERSION,
                request_id: "browser-output-settings".into(),
                tweet: tweet("123456"),
            },
        );
        let BrowserResponse::ArchiveStatus {
            job_id: Some(job_id),
            ..
        } = response
        else {
            panic!("expected persisted archive submission");
        };
        let (schema_version, request_id, spec) = xarchive_storage::Database::open(&database_path)
            .expect("reopen database")
            .archive_job_request(&job_id)
            .expect("read schema")
            .expect("job exists");
        assert_eq!(schema_version, 3);
        assert!(!request_id.is_empty());
        let decoded = crate::executor::decode_execution_spec(schema_version, &spec)
            .expect("decode v3 browser spec");
        assert_eq!(decoded.output_settings, settings);
        let metadata_settings = crate::executor::MetadataOutputSettings {
            export_json: false,
            export_yaml: true,
            ..Default::default()
        };
        let database = xarchive_storage::Database::open(&database_path).unwrap();
        database
            .set_setting(
                "download.metadata_output.v4",
                &serde_json::to_string(&metadata_settings).unwrap(),
                "now",
            )
            .unwrap();
        drop(database);
        let response = transport.handle_request(
            &mut persistence,
            BrowserRequest::ArchiveRequest {
                protocol_version: PROTOCOL_VERSION,
                request_id: "browser-d1".into(),
                tweet: tweet("123457"),
            },
        );
        let BrowserResponse::ArchiveStatus {
            job_id: Some(d1_job),
            ..
        } = response
        else {
            panic!("expected D1 persisted job, got: {response:?}");
        };
        let database = xarchive_storage::Database::open(&database_path).unwrap();
        let (version, _, raw) = database.archive_job_request(&d1_job).unwrap().unwrap();
        assert_eq!(version, 4);
        assert_eq!(
            crate::executor::decode_execution_spec(version, &raw)
                .unwrap()
                .metadata_output,
            Some(metadata_settings)
        );
        assert_eq!(
            decoded
                .downloader_arguments
                .tool_compatibility
                .gallery_dl
                .as_deref(),
            Some("1.28.5")
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn transport_reuses_existing_job_for_duplicate_archive_request() {
        let (transport, _executor) = archive_adapter();
        let mut persistence = InMemoryJobPersistence::default();

        let request = BrowserRequest::ArchiveRequest {
            protocol_version: PROTOCOL_VERSION,
            request_id: "browser-archive-1".to_owned(),
            tweet: tweet("123"),
        };

        let first = transport.handle_request(&mut persistence, request.clone());
        let second = transport.handle_request(&mut persistence, request);

        let BrowserResponse::ArchiveStatus {
            request_id: first_id,
            ..
        } = first
        else {
            panic!("expected first response to be archive_status");
        };
        let BrowserResponse::ArchiveStatus {
            request_id: second_id,
            ..
        } = second
        else {
            panic!("expected second response to be archive_status");
        };

        assert_eq!(first_id, "browser-archive-1");
        assert_eq!(second_id, "browser-archive-1");
    }

    #[test]
    fn transport_reuses_complete_job_across_distinct_timestamps_without_republishing() {
        let root = std::env::temp_dir().join(format!(
            "xarchive-transport-reuse-complete-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("temp dir");
        let db_path = root.join("archive.sqlite3");

        let runtime =
            crate::executor::ExecutorRuntime::with_config(crate::executor::ExecutorConfig {
                telegram_config_file: None,
                telegram: crate::config::TelegramConfig::default(),
                archive_root: root.join("archive"),
                staging_root: root.join("staging"),
                database_path: db_path.clone(),
                sidecar_program: None,
                gallery_dl_program: None,
                sidecar_args: Vec::new(),
                aria2_program: None,
                use_aria2: true,
                network: crate::executor::ExecutorNetworkConfig::default(),
            });
        let transport = BrowserTransportAdapter::new(runtime.service());

        let mut persistence =
            crate::executor::StorageJobPersistence::open(&db_path).expect("open persistence");
        let first_req = BrowserRequest::ArchiveRequest {
            protocol_version: PROTOCOL_VERSION,
            request_id: "browser-archive-1".to_owned(),
            tweet: tweet("2126718363523318254"),
        };
        let BrowserResponse::ArchiveStatus {
            job_id: Some(first_job_id),
            ..
        } = transport.handle_request(&mut persistence, first_req)
        else {
            panic!("expected archive_status");
        };

        // Mark the first job COMPLETE in SQLite (simulating finished publication).
        for state in [
            JobState::Validating,
            JobState::MetadataReady,
            JobState::Downloading,
            JobState::Downloaded,
            JobState::Complete,
        ] {
            persistence
                .persist_state(&crate::executor::JobSnapshot {
                    job_id: first_job_id.clone(),
                    tweet_id: "2126718363523318254".to_owned(),
                    state,
                })
                .expect("advance state");
        }
        let db2 = xarchive_storage::Database::open(&db_path).expect("open db2");

        // Submit a second archive request for the same tweet with a distinct request_id/timestamp.
        let second_req = BrowserRequest::ArchiveRequest {
            protocol_version: PROTOCOL_VERSION,
            request_id: "browser-archive-2".to_owned(),
            tweet: tweet("2126718363523318254"),
        };
        let BrowserResponse::ArchiveStatus {
            request_id: second_req_id,
            job_id: Some(second_job_id),
            state: second_state,
            ..
        } = transport.handle_request(&mut persistence, second_req)
        else {
            panic!("expected reused archive_status");
        };

        assert_eq!(second_req_id, "browser-archive-2");
        assert_eq!(second_job_id, first_job_id);
        assert_eq!(second_state, "COMPLETE");
        assert_eq!(db2.list_recent_jobs(10).expect("list jobs").len(), 1);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn transport_query_status_returns_complete_for_finished_tweet() {
        let root = std::env::temp_dir().join(format!(
            "xarchive-transport-query-complete-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("temp dir");
        let db_path = root.join("archive.sqlite3");

        let runtime =
            crate::executor::ExecutorRuntime::with_config(crate::executor::ExecutorConfig {
                telegram_config_file: None,
                telegram: crate::config::TelegramConfig::default(),
                archive_root: root.join("archive"),
                staging_root: root.join("staging"),
                database_path: db_path.clone(),
                sidecar_program: None,
                gallery_dl_program: None,
                sidecar_args: Vec::new(),
                aria2_program: None,
                use_aria2: true,
                network: crate::executor::ExecutorNetworkConfig::default(),
            });
        let transport = BrowserTransportAdapter::new(runtime.service());

        let mut persistence =
            crate::executor::StorageJobPersistence::open(&db_path).expect("open persistence");
        let req = BrowserRequest::ArchiveRequest {
            protocol_version: PROTOCOL_VERSION,
            request_id: "browser-archive-1".to_owned(),
            tweet: tweet("2126718363523318254"),
        };
        let BrowserResponse::ArchiveStatus {
            job_id: Some(job_id),
            ..
        } = transport.handle_request(&mut persistence, req)
        else {
            panic!("expected archive_status");
        };

        for state in [
            JobState::Validating,
            JobState::MetadataReady,
            JobState::Downloading,
            JobState::Downloaded,
            JobState::Complete,
        ] {
            persistence
                .persist_state(&crate::executor::JobSnapshot {
                    job_id: job_id.clone(),
                    tweet_id: "2126718363523318254".to_owned(),
                    state,
                })
                .expect("advance state");
        }

        let query = BrowserRequest::QueryStatus {
            protocol_version: PROTOCOL_VERSION,
            request_id: "browser-query-1".to_owned(),
            tweet_ids: vec!["2126718363523318254".to_owned()],
        };
        let BrowserResponse::ArchiveStatusBatch { statuses, .. } =
            transport.handle_request(&mut persistence, query)
        else {
            panic!("expected archive_status_batch");
        };
        assert_eq!(statuses.len(), 1);
        assert_eq!(statuses[0].state, "COMPLETE");
        assert_eq!(statuses[0].job_id.as_deref(), Some(job_id.as_str()));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn transport_query_status_returns_complete_for_archived_tweet_without_job() {
        let root = std::env::temp_dir().join(format!(
            "xarchive-transport-query-archived-no-job-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("temp dir");
        let db_path = root.join("archive.sqlite3");

        let db = xarchive_storage::Database::open(&db_path).expect("open db");
        let tweet_row_id = db
            .insert_tweet(
                "2135250983773241851",
                "https://x.com/i/status/2135250983773241851",
                "post",
                "imported",
                "2026-12-22T07:09:57Z",
            )
            .expect("insert tweet");
        let metadata = xarchive_core::ArchiveMetadata {
            schema_version: 1,
            tweet_id: "2135250983773241851".to_owned(),
            url: "https://x.com/i/status/2135250983773241851".to_owned(),
            tweet_type: "post".to_owned(),
            author: xarchive_core::ArchiveAuthor {
                user_id: Some("2099578294786207744".to_owned()),
                username: Some("czhdfjfjd".to_owned()),
                display_name: Some("czh".to_owned()),
            },
            created_at: Some("2026-12-22T05:48:00Z".to_owned()),
            text: "imported".to_owned(),
            media: Vec::new(),
            archived_at: "2026-12-22T07:09:57Z".to_owned(),
            reply_to: None,
            quoted_tweet: None,
        };
        db.update_tweet_metadata(tweet_row_id, &metadata, "Tweets/2135250983773241851")
            .expect("mark tweet archived without job");
        drop(db);

        let runtime =
            crate::executor::ExecutorRuntime::with_config(crate::executor::ExecutorConfig {
                telegram_config_file: None,
                telegram: crate::config::TelegramConfig::default(),
                archive_root: root.join("archive"),
                staging_root: root.join("staging"),
                database_path: db_path.clone(),
                sidecar_program: None,
                gallery_dl_program: None,
                sidecar_args: Vec::new(),
                aria2_program: None,
                use_aria2: true,
                network: crate::executor::ExecutorNetworkConfig::default(),
            });
        let transport = BrowserTransportAdapter::new(runtime.service());
        let mut persistence =
            crate::executor::StorageJobPersistence::open(&db_path).expect("open persistence");

        let query = BrowserRequest::QueryStatus {
            protocol_version: PROTOCOL_VERSION,
            request_id: "browser-query-no-job-1".to_owned(),
            tweet_ids: vec![
                "2135250983773241851".to_owned(),
                "9999999999999999999".to_owned(),
            ],
        };
        let BrowserResponse::ArchiveStatusBatch { statuses, .. } =
            transport.handle_request(&mut persistence, query)
        else {
            panic!("expected archive_status_batch");
        };
        assert_eq!(statuses.len(), 2);
        assert_eq!(statuses[0].tweet_id, "2135250983773241851");
        assert_eq!(statuses[0].state, "COMPLETE");
        assert_eq!(statuses[0].job_id, None);
        assert_eq!(statuses[1].tweet_id, "9999999999999999999");
        assert_eq!(statuses[1].state, "NOT_ARCHIVED");
        assert_eq!(statuses[1].job_id, None);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn transport_replies_with_current_state_on_query_status() {
        let (transport, _executor) = archive_adapter();
        let mut persistence = InMemoryJobPersistence::default();

        // Submit an archive request first
        let archive_request = BrowserRequest::ArchiveRequest {
            protocol_version: PROTOCOL_VERSION,
            request_id: "browser-archive-1".to_owned(),
            tweet: tweet("123"),
        };
        let BrowserResponse::ArchiveStatus { job_id, .. } =
            transport.handle_request(&mut persistence, archive_request)
        else {
            panic!("expected archive_status response");
        };
        let job_id = job_id.expect("expected a job id");

        // Advance job state to Downloading
        persistence
            .persist_state(&crate::executor::JobSnapshot {
                job_id,
                tweet_id: "123".to_owned(),
                state: JobState::Downloading,
            })
            .expect("persist state");

        // Query status
        let query_request = BrowserRequest::QueryStatus {
            protocol_version: PROTOCOL_VERSION,
            request_id: "browser-status-1".to_owned(),
            tweet_ids: vec!["123".to_owned()],
        };

        let response = transport.handle_request(&mut persistence, query_request);

        let BrowserResponse::ArchiveStatusBatch {
            request_id,
            statuses,
            ..
        } = response
        else {
            panic!("expected archive_status_batch response, got {response:?}");
        };

        assert_eq!(request_id, "browser-status-1");
        assert_eq!(statuses.len(), 1);
        assert_eq!(statuses[0].tweet_id, "123");
        assert_eq!(statuses[0].state, "DOWNLOADING");
    }

    #[test]
    fn transport_reports_not_archived_for_query_status_with_no_matching_jobs() {
        let (transport, _executor) = archive_adapter();
        let mut persistence = InMemoryJobPersistence::default();

        let query_request = BrowserRequest::QueryStatus {
            protocol_version: PROTOCOL_VERSION,
            request_id: "browser-status-1".to_owned(),
            tweet_ids: vec!["999".to_owned()],
        };

        let response = transport.handle_request(&mut persistence, query_request);

        let BrowserResponse::ArchiveStatusBatch {
            request_id,
            statuses,
            ..
        } = response
        else {
            panic!("expected archive_status_batch response, got {response:?}");
        };

        assert_eq!(request_id, "browser-status-1");
        assert_eq!(statuses.len(), 1);
        assert_eq!(statuses[0].tweet_id, "999");
        assert_eq!(statuses[0].job_id, None);
        assert_eq!(statuses[0].state, "NOT_ARCHIVED");
    }

    #[test]
    fn transport_reports_error_when_archive_request_validation_fails() {
        let (transport, _executor) = archive_adapter();
        let mut persistence = InMemoryJobPersistence::default();

        let request = BrowserRequest::ArchiveRequest {
            protocol_version: PROTOCOL_VERSION,
            request_id: "browser-invalid-tweet".to_owned(),
            tweet: BrowserTweet {
                tweet_id: "123".to_owned(),
                url: "https://example.com/status/123".to_owned(),
                username: Some("alice".to_owned()),
                display_name: Some("Alice".to_owned()),
                text: Some("archive me".to_owned()),
                created_at: Some("2026-09-12T00:00:00Z".to_owned()),
                tweet_type: "post".to_owned(),
                reply_to: None,
                quoted_tweet: None,
                tags: Vec::new(),
            },
        };

        let response = transport.handle_request(&mut persistence, request);

        let BrowserResponse::Error {
            request_id,
            error_code,
            error_message,
            ..
        } = response
        else {
            panic!("expected error response, got {response:?}");
        };

        assert_eq!(request_id.as_deref(), Some("browser-invalid-tweet"));
        assert_eq!(error_code, "PROTOCOL_ERROR");
        assert!(error_message.contains("tweet URL"));
        assert!(persistence.list_recovery_candidates().unwrap().is_empty());
    }

    #[test]
    fn transport_rejects_invalid_protocol_version_before_persistence() {
        let (transport, _executor) = archive_adapter();
        let mut persistence = InMemoryJobPersistence::default();
        let request = BrowserRequest::ArchiveRequest {
            protocol_version: PROTOCOL_VERSION + 1,
            request_id: "browser-invalid-version".to_owned(),
            tweet: tweet("123"),
        };

        let response = transport.handle_request(&mut persistence, request);

        let BrowserResponse::Error {
            request_id,
            error_code,
            error_message,
            ..
        } = response
        else {
            panic!("expected protocol error response");
        };
        assert_eq!(request_id.as_deref(), Some("browser-invalid-version"));
        assert_eq!(error_code, "PROTOCOL_ERROR");
        assert!(error_message.contains("unsupported protocol version"));
        assert!(persistence.list_recovery_candidates().unwrap().is_empty());
    }
}

#[cfg(all(test, unix))]
mod transport_limit_tests {
    use super::DesktopTransportServer;
    use crate::executor::ArchiveApplicationService;
    use std::io::Write;
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    /// ENG-04: opening connections without ever completing a request must not
    /// consume resources without bound. The accept loop must stay responsive
    /// and keep serving once the burst of clients disconnects.
    #[test]
    fn survives_a_burst_of_incomplete_connections() {
        let directory = std::env::temp_dir().join(format!(
            "xarchive-transport-limit-{}-{}",
            std::process::id(),
            crate::runtime::timestamp_marker()
        ));
        std::fs::create_dir_all(&directory).expect("endpoint directory");
        let endpoint = directory.join("xarchive-limit.sock");

        let executor = crate::executor::JobExecutor::new();
        let service = ArchiveApplicationService::new(&executor);
        let database_path = std::env::temp_dir().join(format!(
            "xarchive-transport-limit-db-{}.sqlite3",
            crate::runtime::timestamp_marker()
        ));
        let server = DesktopTransportServer::start(service, database_path, endpoint.clone())
            .expect("start transport server");

        // More clients than the cap, none of which sends a complete request.
        let mut clients = Vec::new();
        for _ in 0..(DesktopTransportServer::MAX_ACTIVE_CONNECTIONS + 8) {
            match UnixStream::connect(&endpoint) {
                Ok(stream) => clients.push(stream),
                // The kernel backlog may refuse once the cap is hit; that is the
                // intended behavior rather than a failure.
                Err(_) => break,
            }
        }
        std::thread::sleep(Duration::from_millis(200));
        drop(clients);

        // The server must still accept work after the burst drains.
        let mut probe = UnixStream::connect(&endpoint).expect("connect after burst");
        let _ = probe.write_all(b"");
        drop(server);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn connection_limits_are_reasonable_for_local_clients() {
        // Bounds chosen for a single-user local endpoint: enough headroom for
        // concurrent browser and CLI clients, but never unbounded.
        let cap = DesktopTransportServer::MAX_ACTIVE_CONNECTIONS;
        assert!(cap > 0 && cap <= 1024, "unexpected connection cap: {cap}");
        let timeout = DesktopTransportServer::CONNECTION_TIMEOUT;
        assert!(
            timeout >= Duration::from_secs(1) && timeout <= Duration::from_secs(120),
            "unexpected connection timeout: {timeout:?}"
        );
    }
}
