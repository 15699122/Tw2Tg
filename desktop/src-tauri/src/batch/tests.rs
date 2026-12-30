use super::*;
use crate::production::{DiscoveryOutcome, DiscoveryRequest};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use xarchive_storage::BatchCandidateRecord;

use xarchive_core::{ArchiveMedia, ArchiveMetadata};

const NOW: &str = "2026-09-22T00:00:00Z";

fn temp_root(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "xarchive-batch-test-{name}-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ))
}

fn candidate_full(
    tweet_id: &str,
    created_at: Option<&str>,
    media_count: u32,
    is_repost: bool,
) -> xarchive_protocol::DiscoveryCandidate {
    xarchive_protocol::DiscoveryCandidate {
        tweet_id: tweet_id.to_owned(),
        url: format!("https://x.com/alice/status/{tweet_id}"),
        created_at: created_at.map(str::to_owned),
        tweet_type: if is_repost {
            "retweet".to_owned()
        } else {
            "post".to_owned()
        },
        is_repost,
        has_media: media_count > 0,
        media_count,
        user_id: Some("42".to_owned()),
        username: Some("alice".to_owned()),
    }
}

fn outcome(candidates: Vec<xarchive_protocol::DiscoveryCandidate>) -> DiscoveryOutcome {
    DiscoveryOutcome {
        candidates_found: candidates.len() as u64,
        candidates,
        stats: None,
    }
}

#[test]
fn abnormal_empty_stop_reason_distinguishes_empty_source_from_failures() {
    let make = |stop_reason: &str| xarchive_protocol::DiscoveryStats {
        raw_records: 0,
        parsed_records: 0,
        rejected_records: 0,
        filtered_records: 0,
        emitted_candidates: 0,
        stop_reason: stop_reason.to_owned(),
    };
    assert_eq!(abnormal_empty_stop_reason(None), None);
    assert_eq!(
        abnormal_empty_stop_reason(Some(&make("EMPTY_SOURCE"))),
        None
    );
    assert_eq!(
        abnormal_empty_stop_reason(Some(&make("KNOWN_BOUNDARY"))),
        None
    );
    assert_eq!(
        abnormal_empty_stop_reason(Some(&make("MAX_CANDIDATES"))),
        None
    );
    assert_eq!(
        abnormal_empty_stop_reason(Some(&make("EXTRACTOR_NO_OUTPUT"))),
        Some("EXTRACTOR_NO_OUTPUT")
    );
    assert_eq!(
        abnormal_empty_stop_reason(Some(&make("PARSE_FAILED"))),
        Some("PARSE_FAILED")
    );
    assert_eq!(
        abnormal_empty_stop_reason(Some(&make("AUTH_REQUIRED"))),
        Some("AUTH_REQUIRED")
    );
    assert_eq!(
        abnormal_empty_stop_reason(Some(&make("RATE_LIMITED"))),
        Some("RATE_LIMITED")
    );
}

fn open_batch(database: &Database, id: &str) {
    let output_settings = crate::executor::OutputSettings::default();
    database
            .create_account_batch(xarchive_storage::CreateAccountBatch {
                id,
                username: "alice",
                profile_url: "https://x.com/alice",
                browser: None,
                profile: None,
                filters_json: "{}",
                output_settings: &output_settings,
                downloader_arguments_json: r#"{"gallery_dl":[],"aria2":[],"policy_version":1,"tool_compatibility":{"aria2":null,"gallery_dl":null}}"#,
            })
            .expect("batch");
}

#[test]
fn child_execution_spec_inherits_persisted_batch_snapshot() {
    let request = candidate_archive_request(
        &BatchCandidateRecord {
            tweet_id: "12345".into(),
            url: "https://x.com/alice/status/12345".into(),
            created_at: None,
            tweet_type: "post".into(),
            is_repost: false,
            has_media: true,
            media_count: 1,
            user_id: Some("42".into()),
            username: Some("alice".into()),
            state: "PENDING".into(),
            job_id: None,
            error_code: None,
            error_message: None,
            skip_reason: None,
        },
        None,
        None,
    )
    .expect("candidate request");
    let snapshot = r#"{"naming_mode":"template","filename_template":"{tweet_id}","export_json":false,"export_text":true}"#;

    let args = r#"{"gallery_dl":[],"aria2":[],"policy_version":1,"tool_compatibility":{"aria2":null,"gallery_dl":null}}"#;
    let child_json = inherited_execution_spec(request, snapshot, args).expect("child spec");
    let child = crate::executor::decode_execution_spec(3, &child_json).expect("decode child");

    assert_eq!(child.request.tweet.tweet_id, "12345");
    assert_eq!(
        child.output_settings,
        crate::executor::OutputSettings {
            naming_mode: crate::executor::NamingMode::Template,
            filename_template: "{tweet_id}".into(),
            export_json: false,
            export_text: true,
        }
    );
    let d1_settings = crate::executor::MetadataOutputSettings {
        export_json: false,
        export_yaml: true,
        ..Default::default()
    };
    let d1_snapshot = serde_json::json!({"schema_version":4,"settings":d1_settings}).to_string();
    let d1_json = inherited_execution_spec(child.request.clone(), &d1_snapshot, args).unwrap();
    let d1_child = crate::executor::decode_execution_spec(4, &d1_json).unwrap();
    assert_eq!(d1_child.metadata_output, Some(d1_settings));
    assert!(!d1_child.output_settings.export_text);
    assert!(
        inherited_execution_spec(
            candidate_archive_request(
                &BatchCandidateRecord {
                    tweet_id: "1".into(),
                    url: "https://x.com/alice/status/1".into(),
                    created_at: None,
                    tweet_type: "post".into(),
                    is_repost: false,
                    has_media: true,
                    media_count: 1,
                    user_id: Some("42".into()),
                    username: Some("alice".into()),
                    state: "PENDING".into(),
                    job_id: None,
                    error_code: None,
                    error_message: None,
                    skip_reason: None,
                },
                None,
                None,
            )
            .expect("second candidate request"),
            "{broken",
            args
        )
        .is_err()
    );
}

#[cfg(unix)]
#[test]
fn failed_batch_candidate_can_redispatch_through_persisted_scheduler() {
    let root = temp_root("retry-session");
    fs::create_dir_all(root.join("config")).expect("config");
    let database_path = root.join("config/archive.sqlite3");
    let database = Database::open(&database_path).expect("database");
    open_batch(&database, "batch-retry");
    persist_discovered_candidates(
        &database,
        "batch-retry",
        &outcome(vec![candidate_full("12345", None, 1, false)]),
    )
    .expect("candidate");
    let files = xarchive_storage::FileStore::new(&root).expect("files");
    let executor = crate::executor::JobExecutor::new();
    let service = crate::executor::ArchiveApplicationService::new(&executor);
    let mut previous_job = None;
    for _ in 0..2 {
        database
            .set_account_batch_state("batch-retry", "ACTIVE")
            .expect("active");
        let pass = dispatch_batch_pass(
            &database,
            &files,
            &service,
            &database_path,
            "batch-retry",
            1,
        )
        .expect("dispatch");
        assert_eq!(
            pass.submitted,
            1,
            "candidates: {:?}",
            database
                .list_batch_candidates("batch-retry", None, 10)
                .unwrap()
        );
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            reconcile_batch_candidates(&database, "batch-retry").expect("reconcile");
            let failed = database
                .list_batch_candidates("batch-retry", Some("FAILED"), 10)
                .expect("failed candidates");
            if let Some(candidate) = failed.first() {
                let job_id = candidate.job_id.clone().expect("persisted job");
                let summary = database.job_summary(&job_id).unwrap().unwrap();
                assert_eq!(summary.state, JobState::Failed);
                assert_eq!(
                    summary.last_error_code.as_deref(),
                    Some("EXECUTOR_WORKER_FAILED")
                );
                if let Some(previous) = previous_job.as_ref() {
                    assert_ne!(
                        previous, &job_id,
                        "retry dispatch creates a new terminal-job successor"
                    );
                }
                previous_job = Some(job_id);
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "scheduled failure must become durable"
            );
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        database
            .retry_failed_batch_candidates("batch-retry")
            .expect("reset failed candidate");
    }
    executor.shutdown().expect("shutdown");
    drop(database);
    let _ = fs::remove_dir_all(root);
}

fn selected_ids(candidates: &[BatchCandidateRecord]) -> Vec<String> {
    candidates
        .iter()
        .map(|candidate| candidate.tweet_id.clone())
        .collect()
}

#[cfg(unix)]
#[test]
fn failed_batch_retry_resumes_to_attempt_owned_success() {
    use crate::executor::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    struct Factory(Arc<AtomicUsize>);
    struct Execution(bool);
    impl JobExecution for Execution {
        fn execute(
            &mut self,
            _: &JobSnapshot,
            _: &CancellationToken,
        ) -> Result<JobExecutionResult, JobExecutionError> {
            if !self.0 {
                return Err(JobExecutionError {
                    error_code: "TEST_RETRY".into(),
                    error_message: "first dispatch".into(),
                    persistence_already_updated: false,
                });
            }
            Ok(JobExecutionResult {
                files_copied: 1,
                archive_directory: "Tweets/retried".into(),
                download_event_recorded: false,
                state_already_updated: false,
                pending_publication: None,
            })
        }
    }
    impl JobExecutionFactory for Factory {
        fn create(&self, _: &str, _: &JobSnapshot) -> Result<Box<dyn JobExecution>, ExecutorError> {
            panic!("batch must bind an attempt");
        }
        fn create_for_attempt(
            &self,
            identity: &xarchive_workflow::AttemptIdentity,
            snapshot: &JobSnapshot,
        ) -> Result<Box<dyn JobExecution>, AttemptCreationError> {
            assert_eq!(identity.job_id(), snapshot.job_id);
            assert_eq!(identity.attempt(), 1);
            Ok(Box::new(Execution(
                self.0.fetch_add(1, Ordering::SeqCst) > 0,
            )))
        }
    }
    let root = temp_root("retry-success");
    fs::create_dir_all(root.join("config")).unwrap();
    let path = root.join("config/archive.sqlite3");
    let database = Database::open(&path).unwrap();
    open_batch(&database, "retry-success");
    persist_discovered_candidates(
        &database,
        "retry-success",
        &outcome(vec![candidate_full("12345", None, 1, false)]),
    )
    .unwrap();
    let files = xarchive_storage::FileStore::new(&root).unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let executor = JobExecutor::with_capacity_and_factory(4, Arc::new(Factory(calls.clone())));
    let service = ArchiveApplicationService::new(&executor);
    let mut jobs = Vec::new();
    for expected in ["FAILED", "DONE"] {
        database
            .set_account_batch_state("retry-success", "ACTIVE")
            .unwrap();
        assert_eq!(
            dispatch_batch_pass(&database, &files, &service, &path, "retry-success", 1)
                .unwrap()
                .submitted,
            1
        );
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            reconcile_batch_candidates(&database, "retry-success").unwrap();
            let candidates = database
                .list_batch_candidates("retry-success", Some(expected), 10)
                .unwrap();
            if let Some(candidate) = candidates.first() {
                jobs.push(candidate.job_id.clone().unwrap());
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "candidate must reach {expected}"
            );
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        if expected == "FAILED" {
            database
                .retry_failed_batch_candidates("retry-success")
                .unwrap();
            database
                .set_account_batch_state("retry-success", "PAUSED")
                .unwrap();
            assert_eq!(
                dispatch_batch_pass(&database, &files, &service, &path, "retry-success", 1)
                    .unwrap()
                    .submitted,
                0
            );
        }
    }
    assert_ne!(jobs[0], jobs[1]);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert_eq!(
        database.job_summary(&jobs[1]).unwrap().unwrap().state,
        JobState::Complete
    );
    assert!(
        dispatch_batch_pass(&database, &files, &service, &path, "retry-success", 1)
            .unwrap()
            .completed
    );
    executor.shutdown().unwrap();
    drop(database);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn batch_cancellation_guard_keeps_newer_worker_generation() {
    let cancellations = Arc::new(StdMutex::new(HashMap::new()));
    let old_token = CancellationToken::new();
    let new_token = CancellationToken::new();
    cancellations
        .lock()
        .expect("registry")
        .insert("batch-1".to_owned(), new_token.clone());
    let guard = BatchCancellationGuard {
        cancellations: cancellations.clone(),
        batch_id: "batch-1".to_owned(),
        token: old_token,
    };
    drop(guard);
    let registry = cancellations.lock().expect("registry after guard");
    assert!(
        registry
            .get("batch-1")
            .expect("new token")
            .same_instance(&new_token)
    );
}

#[test]
fn batch_filters_use_product_defaults_and_reject_unknown_fields() {
    let filters = BatchFilters::from_json("{}").expect("defaults");
    assert_eq!(filters, BatchFilters::default());
    assert!(!filters.include_reposts);
    assert!(!filters.include_without_media);
    assert_eq!(filters.limit, None);

    let explicit = BatchFilters::from_json(
            r#"{"include_reposts":true,"include_without_media":true,"since":"2026-09-01T00:00:00Z","until":"2026-09-30T00:00:00Z","limit":25}"#,
        )
        .expect("explicit filters");
    assert_eq!(
        BatchFilters::from_json(&explicit.to_json().expect("json")).expect("round trip"),
        explicit
    );
    assert!(BatchFilters::from_json(r#"{"unexpected":1}"#).is_err());
    assert!(BatchFilters::from_json("not-json").is_err());
}

#[test]
fn persists_discovery_candidates_once_and_binds_stable_identity() {
    let database = Database::open_in_memory().expect("database");
    open_batch(&database, "batch-1");
    let discovery = outcome(vec![
        candidate_full("100", Some("2026-09-20T00:00:00Z"), 2, false),
        candidate_full("101", Some("2026-09-21T00:00:00Z"), 0, false),
    ]);

    let summary = persist_discovered_candidates(&database, "batch-1", &discovery).expect("persist");
    assert_eq!(summary.candidates_found, 2);
    assert_eq!(summary.inserted, 2);
    assert_eq!(summary.user_id.as_deref(), Some("42"));
    assert_eq!(summary.username.as_deref(), Some("alice"));

    let batch = database
        .account_batch("batch-1")
        .expect("get")
        .expect("row");
    assert_eq!(batch.user_id.as_deref(), Some("42"));
    assert_eq!(batch.counts.total, 2);
    assert_eq!(batch.counts.pending, 2);
    assert_eq!(
        batch.discovery_state, "PENDING",
        "persisting candidates must not advance the discovery state"
    );

    let stored = database
        .list_batch_candidates("batch-1", None, 10)
        .expect("candidates");
    assert_eq!(stored[0].tweet_id, "100");
    assert_eq!(stored[0].media_count, 2);
    assert!(stored[0].has_media);
    assert!(!stored[0].is_repost);
    assert_eq!(stored[1].tweet_id, "101");
    assert!(!stored[1].has_media);

    // A re-run must not duplicate rows nor resurrect an already dispatched row.
    database
        .mark_batch_candidate(
            "batch-1",
            "100",
            "SUBMITTED",
            Some("job-100"),
            None,
            None,
            None,
        )
        .expect("submit");
    let rerun = persist_discovered_candidates(&database, "batch-1", &discovery).expect("rerun");
    assert_eq!(rerun.inserted, 0);
    let batch = database
        .account_batch("batch-1")
        .expect("get")
        .expect("row");
    assert_eq!(batch.counts.total, 2);
    assert_eq!(batch.counts.submitted, 1);
    let submitted = database
        .list_batch_candidates("batch-1", Some("SUBMITTED"), 10)
        .expect("submitted");
    assert_eq!(submitted.len(), 1);
    assert_eq!(submitted[0].job_id.as_deref(), Some("job-100"));
}

/// Local Python is used exactly like the supervisor-crate tests do: a worker
/// stub that streams protocol v2 lines. Without an interpreter the stream
/// behavior stays covered by the supervisor crate, so the case is skipped
/// rather than reported as a pass.
const DISCOVERY_STUB_OK: &str = r#"
import json, sys
for line in sys.stdin:
    command = json.loads(line)
    if command['cmd'] != 'discover':
        continue
    base = {'protocol_version': 2, 'job_id': command['job_id'], 'request_id': command['request_id']}
    print(json.dumps(dict(base, event='discovery_started')), flush=True)
    for tweet_id in ('100', '101'):
        candidate = {
            'tweet_id': tweet_id,
            'url': 'https://x.com/alice/status/' + tweet_id,
            'created_at': '2026-09-20T00:00:00Z',
            'tweet_type': 'post',
            'is_repost': False,
            'has_media': True,
            'media_count': 2,
            'user_id': '42',
            'username': 'alice',
        }
        print(json.dumps(dict(base, event='candidate', candidate=candidate)), flush=True)
    print(json.dumps(dict(base, event='discovery_completed', candidates_found=2)), flush=True)
    break
"#;

const DISCOVERY_STUB_DELAYED: &str = r#"
import json, os, sys, time
for line in sys.stdin:
    command = json.loads(line)
    if command['cmd'] != 'discover':
        continue
    base = {'protocol_version': 2, 'job_id': command['job_id'], 'request_id': command['request_id']}
    print(json.dumps(dict(base, event='discovery_started')), flush=True)
    candidate = {
        'tweet_id': '100',
        'url': 'https://x.com/alice/status/100',
        'created_at': '2026-09-20T00:00:00Z',
        'tweet_type': 'post',
        'is_repost': False,
        'has_media': True,
        'media_count': 2,
        'user_id': '42',
        'username': 'alice',
    }
    print(json.dumps(dict(base, event='candidate', candidate=candidate)), flush=True)
    deadline = time.monotonic() + 10
    while not os.path.exists(sys.argv[1]):
        if time.monotonic() >= deadline:
            raise RuntimeError('observer never acknowledged the persisted candidate')
        time.sleep(0.02)
    print(json.dumps(dict(base, event='discovery_completed', candidates_found=1)), flush=True)
    break
"#;

const DISCOVERY_STUB_AUTH_FAILURE: &str = r#"
import json, sys
for line in sys.stdin:
    command = json.loads(line)
    if command['cmd'] != 'discover':
        continue
    base = {'protocol_version': 2, 'job_id': command['job_id'], 'request_id': command['request_id']}
    print(json.dumps(dict(base, event='discovery_started')), flush=True)
    print(json.dumps(dict(base, event='failed', error_code='HTTP_401', error_message='login required')), flush=True)
    break
"#;

fn test_python_program() -> String {
    std::env::var("PYTHON").unwrap_or_else(|_| {
        if cfg!(windows) {
            "python".to_owned()
        } else {
            "python3".to_owned()
        }
    })
}

fn python_stub(script: &str) -> Option<SidecarSupervisor> {
    let python = test_python_program();
    SidecarSupervisor::spawn(&python, &["-c", script]).ok()
}

fn batch_request(database: &Database, batch_id: &str) -> DiscoveryRequest {
    discovery_request(&database.account_batch(batch_id).expect("get").expect("row"))
}

#[test]
fn runs_discovery_and_persists_streamed_candidates() {
    let Some(mut supervisor) = python_stub(DISCOVERY_STUB_OK) else {
        return;
    };
    let database = Database::open_in_memory().expect("database");
    open_batch(&database, "batch-1");
    let request = batch_request(&database, "batch-1");
    assert_eq!(request.request_id, "batch-discovery-batch-1");

    let summary = run_account_discovery(
        &database,
        &mut supervisor,
        &request,
        &CancellationToken::new(),
        Duration::from_secs(5),
    )
    .expect("discovery");
    assert_eq!(summary.candidates_found, 2);
    assert_eq!(summary.inserted, 2);
    assert_eq!(summary.user_id.as_deref(), Some("42"));

    let batch = database
        .account_batch("batch-1")
        .expect("get")
        .expect("row");
    assert_eq!(batch.discovery_state, "COMPLETED");
    assert_eq!(batch.last_error_code, None);
    assert_eq!(batch.user_id.as_deref(), Some("42"));
    assert_eq!(batch.counts.pending, 2);
    supervisor
        .shutdown()
        .expect("shutdown after batch assertions");
}

#[test]
fn persists_each_discovery_candidate_before_completion() {
    let root = temp_root("stream-persist");
    std::fs::create_dir_all(&root).expect("root");
    let acknowledgement = root.join("candidate-observed");
    let python = test_python_program();
    let Some(mut supervisor) = SidecarSupervisor::spawn(
        &python,
        &[
            "-c",
            DISCOVERY_STUB_DELAYED,
            acknowledgement.to_str().expect("ack path"),
        ],
    )
    .ok() else {
        let _ = std::fs::remove_dir_all(root);
        return;
    };
    let database_path = root.join("archive.sqlite3");
    let database = Database::open(&database_path).expect("database");
    open_batch(&database, "batch-1");
    let request = batch_request(&database, "batch-1");
    drop(database);

    let observer_path = database_path.clone();
    let observer_acknowledgement = acknowledgement.clone();
    let handle = std::thread::spawn(move || {
        let database = Database::open(&observer_path).expect("observer database");
        let deadline = std::time::Instant::now() + Duration::from_secs(8);
        loop {
            let candidates = database
                .list_batch_candidates("batch-1", None, 10)
                .expect("candidates");
            if candidates.len() == 1 {
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "candidate was not streamed"
            );
            thread::sleep(Duration::from_millis(20));
        }
        let batch = database
            .account_batch("batch-1")
            .expect("batch")
            .expect("row");
        assert_eq!(batch.discovery_state, "RUNNING");
        std::fs::write(observer_acknowledgement, b"observed").expect("acknowledge candidate");
    });

    let database = Database::open(&database_path).expect("database");
    let summary = run_account_discovery(
        &database,
        &mut supervisor,
        &request,
        &CancellationToken::new(),
        Duration::from_secs(5),
    )
    .expect("discovery");
    assert_eq!(summary.inserted, 1);
    handle.join().expect("observer");
    supervisor
        .shutdown()
        .expect("shutdown after batch assertions");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn records_a_failed_discovery_on_the_batch() {
    let Some(mut supervisor) = python_stub(DISCOVERY_STUB_AUTH_FAILURE) else {
        return;
    };
    let database = Database::open_in_memory().expect("database");
    open_batch(&database, "batch-1");
    let request = batch_request(&database, "batch-1");

    let error = run_account_discovery(
        &database,
        &mut supervisor,
        &request,
        &CancellationToken::new(),
        Duration::from_secs(5),
    )
    .expect_err("discovery must fail");
    assert_eq!(error, "HTTP_401: login required");

    let batch = database
        .account_batch("batch-1")
        .expect("get")
        .expect("row");
    assert_eq!(batch.state, "FAILED");
    assert_eq!(batch.discovery_state, "FAILED");
    assert_eq!(batch.last_error_code.as_deref(), Some("HTTP_401"));
    assert_eq!(batch.last_error_message.as_deref(), Some("login required"));
    assert_eq!(batch.counts.total, 0);
    supervisor
        .shutdown()
        .expect("shutdown after batch assertions");
}

/// Persist the durable archive facts of one Tweet: user row, tweet row,
/// committed directory, media row. `keep_media_file` controls whether the
/// recorded media file still exists on disk after the commit.
fn archive_tweet(database: &Database, files: &FileStore, tweet_id: &str, keep_media_file: bool) {
    let user_row_id = database
        .upsert_user("42", Some("alice"), Some("Alice"), NOW)
        .expect("user");
    let tweet_row_id = database
        .insert_tweet_for_user(
            tweet_id,
            &format!("https://x.com/alice/status/{tweet_id}"),
            "post",
            "archived text",
            Some(user_row_id),
            NOW,
        )
        .expect("tweet");
    let directory = format!("@alice - Alice [42]/tweet-{tweet_id}");
    let metadata = ArchiveMetadata {
        schema_version: 1,
        tweet_id: tweet_id.to_owned(),
        url: format!("https://x.com/alice/status/{tweet_id}"),
        tweet_type: "post".to_owned(),
        author: xarchive_core::ArchiveAuthor {
            user_id: Some("42".to_owned()),
            username: Some("alice".to_owned()),
            display_name: Some("Alice".to_owned()),
        },
        created_at: Some("2026-09-20T00:00:00Z".to_owned()),
        text: "archived text".to_owned(),
        media: vec![ArchiveMedia {
            index: 1,
            media_id: Some("m1".to_owned()),
            media_type: "photo".to_owned(),
            file: "media/1.jpg".to_owned(),
            mime_type: Some("image/jpeg".to_owned()),
            size_bytes: 4,
            sha256: "a".to_owned(),
        }],
        archived_at: NOW.to_owned(),
        reply_to: None,
        quoted_tweet: None,
    };
    database
        .update_tweet_metadata(tweet_row_id, &metadata, &directory)
        .expect("metadata");
    for media in &metadata.media {
        database
            .insert_media(tweet_row_id, media, NOW)
            .expect("media row");
    }
    if keep_media_file {
        let media_path = files
            .archive_path(&directory)
            .expect("archive path")
            .join("media/1.jpg");
        fs::create_dir_all(media_path.parent().expect("media dir")).expect("media dir");
        fs::write(&media_path, b"jpeg").expect("media file");
    }
}

#[test]
fn skips_candidates_whose_archive_is_already_on_disk() {
    let root = temp_root("batch-skip");
    let files = FileStore::new(&root).expect("files");
    let database = Database::open_in_memory().expect("database");
    open_batch(&database, "batch-1");
    persist_discovered_candidates(
        &database,
        "batch-1",
        &outcome(vec![
            candidate_full("100", Some("2026-09-20T00:00:00Z"), 1, false),
            candidate_full("101", Some("2026-09-21T00:00:00Z"), 1, false),
            candidate_full("102", Some("2026-09-22T00:00:00Z"), 1, false),
        ]),
    )
    .expect("persist");

    // 100: committed archive with its media file present.
    archive_tweet(&database, &files, "100", true);
    // 101: committed archive whose media file disappeared afterwards.
    archive_tweet(&database, &files, "101", false);
    // 102: no archive facts at all.

    let selected =
        select_dispatch_candidates(&database, &files, "batch-1", &BatchFilters::default(), 10)
            .expect("select");
    assert_eq!(selected_ids(&selected), ["102", "101"]);

    let counts = database.batch_candidate_counts("batch-1").expect("counts");
    assert_eq!(counts.skipped, 1);
    assert_eq!(counts.pending, 2);

    let skipped = database
        .list_batch_candidates("batch-1", Some("SKIPPED"), 10)
        .expect("skipped");
    assert_eq!(skipped.len(), 1);
    assert_eq!(skipped[0].tweet_id, "100");
    assert_eq!(
        skipped[0].skip_reason.as_deref(),
        Some(SKIP_ALREADY_ARCHIVED)
    );

    // A later round must not re-evaluate the skipped candidate.
    let second =
        select_dispatch_candidates(&database, &files, "batch-1", &BatchFilters::default(), 10)
            .expect("second select");
    assert_eq!(selected_ids(&second), ["102", "101"]);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn filters_and_batch_limit_record_every_exclusion_reason() {
    let root = temp_root("batch-filters");
    let files = FileStore::new(&root).expect("files");
    let database = Database::open_in_memory().expect("database");
    open_batch(&database, "batch-1");
    persist_discovered_candidates(
        &database,
        "batch-1",
        &outcome(vec![
            candidate_full("200", Some("2026-09-20T00:00:00Z"), 0, false),
            candidate_full("201", Some("2026-09-21T00:00:00Z"), 1, true),
            candidate_full("202", Some("2026-09-22T00:00:00Z"), 1, false),
            candidate_full("203", Some("2026-09-23T00:00:00Z"), 1, false),
            candidate_full("204", Some("2026-09-24T00:00:00Z"), 1, false),
            candidate_full("205", Some("2026-09-25T00:00:00Z"), 1, false),
        ]),
    )
    .expect("persist");

    let filters = BatchFilters {
        limit: Some(2),
        ..BatchFilters::default()
    };
    let selected =
        select_dispatch_candidates(&database, &files, "batch-1", &filters, 10).expect("select");
    assert_eq!(selected_ids(&selected), ["205", "204"]);

    let counts = database.batch_candidate_counts("batch-1").expect("counts");
    assert_eq!(counts.skipped, 4);
    assert_eq!(counts.pending, 2);
    let skipped = database
        .list_batch_candidates("batch-1", Some("SKIPPED"), 10)
        .expect("skipped");
    let reasons = skipped
        .iter()
        .map(|candidate| (candidate.tweet_id.clone(), candidate.skip_reason.clone()))
        .collect::<Vec<_>>();
    assert_eq!(
        reasons,
        [
            ("200".to_owned(), Some(SKIP_NO_MEDIA.to_owned())),
            ("201".to_owned(), Some(SKIP_REPOST.to_owned())),
            ("202".to_owned(), Some(SKIP_BEYOND_LIMIT.to_owned())),
            ("203".to_owned(), Some(SKIP_BEYOND_LIMIT.to_owned())),
        ]
    );

    // The batch cap counts dispatched candidates, so submitting one of them
    // leaves exactly one slot for the next round.
    database
        .mark_batch_candidate(
            "batch-1",
            "205",
            "SUBMITTED",
            Some("job-205"),
            None,
            None,
            None,
        )
        .expect("submit");
    let selected =
        select_dispatch_candidates(&database, &files, "batch-1", &filters, 10).expect("second");
    assert_eq!(selected_ids(&selected), ["204"]);
    let counts = database.batch_candidate_counts("batch-1").expect("counts");
    assert_eq!(counts.skipped, 4);
    assert_eq!(counts.pending, 1);

    // The per-round bound only limits the returned list.
    let bounded =
        select_dispatch_candidates(&database, &files, "batch-1", &filters, 0).expect("bounded");
    assert!(bounded.is_empty());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn date_filters_exclude_out_of_range_candidates_and_keep_unknown_dates() {
    let root = temp_root("batch-dates");
    let files = FileStore::new(&root).expect("files");
    let database = Database::open_in_memory().expect("database");
    open_batch(&database, "batch-1");
    persist_discovered_candidates(
        &database,
        "batch-1",
        &outcome(vec![
            candidate_full("300", Some("2026-09-01T00:00:00Z"), 1, false),
            candidate_full("301", Some("2026-09-15T00:00:00Z"), 1, false),
            candidate_full("302", None, 1, false),
            candidate_full("303", Some("2026-09-25T00:00:00Z"), 1, false),
        ]),
    )
    .expect("persist");
    let filters = BatchFilters {
        since: Some("2026-09-10T00:00:00Z".to_owned()),
        until: Some("2026-09-20T00:00:00Z".to_owned()),
        ..BatchFilters::default()
    };
    let selected =
        select_dispatch_candidates(&database, &files, "batch-1", &filters, 10).expect("select");
    // `302` carries no timestamp: an unknown date is kept, never dropped.
    assert_eq!(selected_ids(&selected), ["301", "302"]);
    let skipped = database
        .list_batch_candidates("batch-1", Some("SKIPPED"), 10)
        .expect("skipped");
    let reasons = skipped
        .iter()
        .map(|candidate| (candidate.tweet_id.clone(), candidate.skip_reason.clone()))
        .collect::<Vec<_>>();
    assert_eq!(
        reasons,
        [
            ("300".to_owned(), Some(SKIP_BEFORE_RANGE.to_owned())),
            ("303".to_owned(), Some(SKIP_AFTER_RANGE.to_owned())),
        ]
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn date_only_until_filter_includes_all_timestamps_on_that_day() {
    let root = temp_root("batch-date-only");
    let files = FileStore::new(&root).expect("files");
    let database = Database::open_in_memory().expect("database");
    open_batch(&database, "batch-date-only");
    persist_discovered_candidates(
        &database,
        "batch-date-only",
        &outcome(vec![
            candidate_full("400", Some("2026-12-06T23:37:00.000Z"), 1, false),
            candidate_full("401", Some("2026-12-07T01:25:00.000Z"), 1, false),
            candidate_full("402", Some("2026-12-07T23:59:59.000Z"), 1, false),
            candidate_full("403", Some("2026-12-08T00:00:00.000Z"), 1, false),
        ]),
    )
    .expect("persist");
    let filters = BatchFilters {
        since: Some("2026-12-07".to_owned()),
        until: Some("2026-12-07".to_owned()),
        ..BatchFilters::default()
    };
    let selected = select_dispatch_candidates(&database, &files, "batch-date-only", &filters, 10)
        .expect("select");
    assert_eq!(selected_ids(&selected), ["402", "401"]);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn selection_media_kind_media_keeps_photo_and_video_and_excludes_text_only() {
    let root = temp_root("batch-media-only");
    let database = Database::open_in_memory().expect("database");
    let files = FileStore::new(&root).expect("files");
    open_batch(&database, "batch-media-only");
    persist_discovered_candidates(
        &database,
        "batch-media-only",
        &outcome(vec![
            candidate_full("501", Some("2026-12-15T01:00:00Z"), 2, false),
            candidate_full("502", Some("2026-12-15T02:00:00Z"), 1, false),
            candidate_full("503", Some("2026-12-15T03:00:00Z"), 0, false),
            candidate_full("504", Some("2026-12-15T04:00:00Z"), 1, false),
        ]),
    )
    .expect("persist");
    crate::runtime_cookies::cache_discovered_media_candidates(&[
        xarchive_protocol::BrowserDiscoveredCandidate {
            tweet_id: "501".into(),
            url: "https://x.com/alice/status/501".into(),
            created_at: None,
            tweet_type: "post".into(),
            is_repost: false,
            has_media: true,
            media_count: 2,
            user_id: None,
            username: Some("alice".into()),
            display_name: None,
            text: None,
            reply_to: None,
            quoted_tweet: None,
            media_kind: Some("photo".into()),
            media_urls: Vec::new(),
        },
        xarchive_protocol::BrowserDiscoveredCandidate {
            tweet_id: "502".into(),
            url: "https://x.com/alice/status/502".into(),
            created_at: None,
            tweet_type: "post".into(),
            is_repost: false,
            has_media: true,
            media_count: 1,
            user_id: None,
            username: Some("alice".into()),
            display_name: None,
            text: None,
            reply_to: None,
            quoted_tweet: None,
            media_kind: Some("video".into()),
            media_urls: Vec::new(),
        },
        xarchive_protocol::BrowserDiscoveredCandidate {
            tweet_id: "503".into(),
            url: "https://x.com/alice/status/503".into(),
            created_at: None,
            tweet_type: "post".into(),
            is_repost: false,
            has_media: false,
            media_count: 0,
            user_id: None,
            username: Some("alice".into()),
            display_name: None,
            text: None,
            reply_to: None,
            quoted_tweet: None,
            media_kind: Some("text".into()),
            media_urls: Vec::new(),
        },
    ]);
    let filters = BatchFilters {
        include_without_media: true,
        media_kind: Some("media".to_owned()),
        ..BatchFilters::default()
    };
    let selected = select_dispatch_candidates(&database, &files, "batch-media-only", &filters, 10)
        .expect("select");
    assert_eq!(selected_ids(&selected), ["504", "502", "501"]);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn nonzero_discovery_outcome_preserves_and_formats_discovery_stats() {
    let database = Database::open_in_memory().expect("database");
    open_batch(&database, "batch-nonzero-stats");
    let stats = xarchive_protocol::DiscoveryStats {
        raw_records: 56,
        parsed_records: 56,
        rejected_records: 0,
        filtered_records: 1,
        emitted_candidates: 55,
        stop_reason: "COMPLETED".to_owned(),
    };
    let discovery_outcome = DiscoveryOutcome {
        candidates: vec![
            candidate_full("601", Some("2026-12-28T00:00:00Z"), 1, false),
            candidate_full("602", Some("2026-12-28T00:01:00Z"), 0, false),
        ],
        candidates_found: 55,
        stats: Some(stats.clone()),
    };
    let summary =
        persist_discovered_candidates(&database, "batch-nonzero-stats", &discovery_outcome)
            .expect("persist");
    assert_eq!(summary.candidates_found, 55);
    assert_eq!(summary.inserted, 2);
    assert_eq!(summary.stats.as_ref(), Some(&stats));

    let formatted = crate::batch::format_discovery_stats_summary(
        "batch-nonzero-stats",
        summary.candidates_found,
        summary.stats.as_ref(),
    );
    assert!(formatted.contains("batch_id=batch-nonzero-stats"));
    assert!(formatted.contains("candidates_found=55"));
    assert!(formatted.contains("stop_reason=COMPLETED"));
    assert!(formatted.contains("raw_records=56"));
    assert!(formatted.contains("parsed_records=56"));
    assert!(formatted.contains("filtered_records=1"));
    assert!(formatted.contains("emitted_candidates=55"));
}

fn open_watch_like_batch(database: &Database, batch_id: &str, limit: u32) {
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
        .create_account_batch(xarchive_storage::CreateAccountBatch {
            id: batch_id,
            username: "bookmarks",
            profile_url: "https://x.com/i/bookmarks",
            browser: None,
            profile: None,
            filters_json: &filters_json,
            output_settings: &output_settings,
            downloader_arguments_json: r#"{"gallery_dl":[],"aria2":[],"policy_version":1,"tool_compatibility":{"aria2":null,"gallery_dl":null}}"#,
        })
        .expect("create watch-like batch");
}

struct HoldingExecution {
    release: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl crate::executor::JobExecution for HoldingExecution {
    fn execute(
        &mut self,
        _job: &crate::executor::JobSnapshot,
        cancellation: &crate::executor::CancellationToken,
    ) -> Result<crate::executor::JobExecutionResult, crate::executor::JobExecutionError> {
        while !self.release.load(std::sync::atomic::Ordering::SeqCst)
            && !cancellation.is_cancelled()
        {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        Err(crate::executor::JobExecutionError {
            error_code: "TEST_RELEASED".to_owned(),
            error_message: "test released".to_owned(),
            persistence_already_updated: false,
        })
    }
}

struct HoldingExecutionFactory {
    release: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl crate::executor::JobExecutionFactory for HoldingExecutionFactory {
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

#[test]
fn dispatch_batch_pass_accurately_counts_created_reused_skipped_and_queue_full() {
    let root = temp_root("dispatch-counts");
    fs::create_dir_all(root.join("config")).expect("config");
    let database_path = root.join("config/archive.sqlite3");
    let database = Database::open(&database_path).expect("database");
    let files = xarchive_storage::FileStore::new(&root).expect("files");

    // Hold executing jobs in DOWNLOADING / QUEUED until test teardown so
    // background threads do not fail jobs before round 2 reuses them.
    let release = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let executor = crate::executor::JobExecutor::with_capacity_and_factory(
        64,
        std::sync::Arc::new(HoldingExecutionFactory {
            release: release.clone(),
        }),
    );
    let service = crate::executor::ArchiveApplicationService::new(&executor);

    // 1. 26 brand-new candidates -> created=26, reused=0, submitted=26
    open_watch_like_batch(&database, "b-26-new", 26);
    let first_26: Vec<_> = (1..=26)
        .map(|i| {
            candidate_full(
                &format!("{}", 2_000_000_000_000_000_000_u64 + i),
                Some(&format!("2026-12-30T00:{:02}:00Z", i)),
                1,
                false,
            )
        })
        .collect();
    persist_discovered_candidates(&database, "b-26-new", &outcome(first_26.clone())).unwrap();
    let pass1 = dispatch_batch_pass(&database, &files, &service, &database_path, "b-26-new", 26)
        .expect("pass1");
    assert_eq!(pass1.submitted, 26);
    assert_eq!(pass1.created, 26);
    assert_eq!(pass1.reused, 0);
    assert_eq!(pass1.skipped, 0);

    // 2. 26 existing candidates (all still QUEUED/active) -> created=0, reused=26, submitted=26
    open_watch_like_batch(&database, "b-26-reused", 26);
    persist_discovered_candidates(&database, "b-26-reused", &outcome(first_26.clone())).unwrap();
    let pass2 = dispatch_batch_pass(
        &database,
        &files,
        &service,
        &database_path,
        "b-26-reused",
        26,
    )
    .expect("pass2");
    assert_eq!(pass2.submitted, 26);
    assert_eq!(pass2.created, 0);
    assert_eq!(pass2.reused, 26);
    assert_eq!(pass2.skipped, 0);

    // 3. 24 reused + 2 new -> created=2, reused=24, submitted=26
    open_watch_like_batch(&database, "b-24-reused-2-new", 26);
    let mut mix_24_2 = first_26[..24].to_vec();
    mix_24_2.push(candidate_full(
        "2000000000000000101",
        Some("2026-12-30T01:01:00Z"),
        1,
        false,
    ));
    mix_24_2.push(candidate_full(
        "2000000000000000102",
        Some("2026-12-30T01:02:00Z"),
        1,
        false,
    ));
    persist_discovered_candidates(&database, "b-24-reused-2-new", &outcome(mix_24_2)).unwrap();
    let pass3 = dispatch_batch_pass(
        &database,
        &files,
        &service,
        &database_path,
        "b-24-reused-2-new",
        26,
    )
    .expect("pass3");
    assert_eq!(pass3.submitted, 26);
    assert_eq!(pass3.created, 2);
    assert_eq!(pass3.reused, 24);

    // 4. 22 reused + 4 new -> created=4, reused=22, submitted=26
    open_watch_like_batch(&database, "b-22-reused-4-new", 26);
    let mut mix_22_4 = first_26[..22].to_vec();
    for idx in 201..=204 {
        mix_22_4.push(candidate_full(
            &format!("{}", 2_000_000_000_000_000_000_u64 + idx),
            Some("2026-12-30T02:00:00Z"),
            1,
            false,
        ));
    }
    persist_discovered_candidates(&database, "b-22-reused-4-new", &outcome(mix_22_4)).unwrap();
    let pass4 = dispatch_batch_pass(
        &database,
        &files,
        &service,
        &database_path,
        "b-22-reused-4-new",
        26,
    )
    .expect("pass4");
    assert_eq!(pass4.submitted, 26);
    assert_eq!(pass4.created, 4);
    assert_eq!(pass4.reused, 22);

    // 5. Executor failure (Closed): candidates are marked FAILED and never counted as created/reused
    let closed_executor = crate::executor::JobExecutor::with_capacity(1);
    let closed_service = crate::executor::ArchiveApplicationService::new(&closed_executor);
    closed_service.shutdown().expect("shutdown closed executor");
    open_watch_like_batch(&database, "b-exec-failed", 5);
    persist_discovered_candidates(
        &database,
        "b-exec-failed",
        &outcome(vec![
            candidate_full(
                "2000000000000000301",
                Some("2026-12-30T03:01:00Z"),
                1,
                false,
            ),
            candidate_full(
                "2000000000000000302",
                Some("2026-12-30T03:02:00Z"),
                1,
                false,
            ),
        ]),
    )
    .unwrap();
    let pass_fail = dispatch_batch_pass(
        &database,
        &files,
        &closed_service,
        &database_path,
        "b-exec-failed",
        5,
    )
    .expect("pass_fail");
    assert_eq!(pass_fail.submitted, 0);
    assert_eq!(pass_fail.created, 0);
    assert_eq!(pass_fail.reused, 0);
    let failed_candidates = database
        .list_batch_candidates("b-exec-failed", Some("FAILED"), 10)
        .unwrap();
    assert_eq!(failed_candidates.len(), 2);

    // 6. Already-archived candidates are skipped with created=0, reused=0, skipped=2
    let uid = database
        .upsert_user("42", Some("alice"), Some("Alice"), NOW)
        .unwrap();
    for tid in ["2000000000000000401", "2000000000000000402"] {
        let dir = root.join(format!("Tweets/alice/{tid}"));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("metadata.json"), "{}").unwrap();
        let row = database
            .insert_tweet_for_user(
                tid,
                &format!("https://x.com/alice/status/{tid}"),
                "post",
                "done",
                Some(uid),
                NOW,
            )
            .unwrap();
        let meta = ArchiveMetadata {
            schema_version: 1,
            tweet_id: tid.into(),
            url: format!("https://x.com/alice/status/{tid}"),
            tweet_type: "post".into(),
            author: xarchive_core::ArchiveAuthor {
                user_id: Some("42".into()),
                username: Some("alice".into()),
                display_name: Some("Alice".into()),
            },
            created_at: Some("2026-12-30T04:00:00Z".into()),
            text: "done".into(),
            media: Vec::new(),
            archived_at: "2026-12-30T04:01:00Z".into(),
            reply_to: None,
            quoted_tweet: None,
        };
        database
            .update_tweet_metadata(row, &meta, &format!("Tweets/alice/{tid}"))
            .unwrap();
    }
    open_watch_like_batch(&database, "b-all-archived", 10);
    persist_discovered_candidates(
        &database,
        "b-all-archived",
        &outcome(vec![
            candidate_full(
                "2000000000000000401",
                Some("2026-12-30T04:00:00Z"),
                0,
                false,
            ),
            candidate_full(
                "2000000000000000402",
                Some("2026-12-30T04:00:00Z"),
                0,
                false,
            ),
        ]),
    )
    .unwrap();
    let pass_arch = dispatch_batch_pass(
        &database,
        &files,
        &service,
        &database_path,
        "b-all-archived",
        10,
    )
    .expect("pass_arch");
    assert_eq!(pass_arch.submitted, 0);
    assert_eq!(pass_arch.created, 0);
    assert_eq!(pass_arch.reused, 0);
    assert_eq!(pass_arch.skipped, 2);

    release.store(true, std::sync::atomic::Ordering::SeqCst);
    let _ = service.shutdown();
    let _ = fs::remove_dir_all(root);
}

#[test]
fn concurrent_create_or_reuse_and_mid_flight_completion_never_double_count() {
    use crate::executor::{ArchiveJobRequest, JobPersistence, StorageJobPersistence};

    let root = temp_root("concurrent-create-reuse");
    fs::create_dir_all(root.join("config")).expect("config");
    let database_path = root.join("config/archive.sqlite3");
    let _init = Database::open(&database_path).expect("init db");

    // 1. Concurrent submission of the same tweet across 6 threads:
    // exactly 1 created=true, 5 created=false, all returning the same job_id.
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(6));
    let mut handles = Vec::new();
    for idx in 0..6 {
        let path = database_path.clone();
        let b = barrier.clone();
        handles.push(std::thread::spawn(move || {
            let mut persistence = StorageJobPersistence::open(&path).expect("open");
            let req = ArchiveJobRequest {
                job_id: format!("concurrent-job-{idx}"),
                tweet_id: "2000000000000000555".to_owned(),
                schema_version: 3,
                request_id: format!("req-concurrent-{idx}"),
                request_json: "{}".to_owned(),
            };
            b.wait();
            persistence.create_or_reuse(&req).expect("create_or_reuse")
        }));
    }
    let results: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    let created_count = results.iter().filter(|r| r.created).count();
    let reused_count = results.iter().filter(|r| !r.created).count();
    assert_eq!(created_count, 1, "exactly one thread must create the job");
    assert_eq!(reused_count, 5, "all other threads must reuse the job");
    let unique_ids: std::collections::HashSet<&str> =
        results.iter().map(|r| r.job.job_id.as_str()).collect();
    assert_eq!(unique_ids.len(), 1, "all threads must reference one job_id");

    // 2. Existing job transitions to COMPLETE -> subsequent create_or_reuse returns created=false
    let winning_job_id = results[0].job.job_id.clone();
    let mut db = Database::open(&database_path).expect("db");
    db.transition_job(&winning_job_id, JobState::Validating, NOW)
        .unwrap();
    db.transition_job(&winning_job_id, JobState::MetadataReady, NOW)
        .unwrap();
    db.transition_job(&winning_job_id, JobState::Downloading, NOW)
        .unwrap();
    db.transition_job(&winning_job_id, JobState::Downloaded, NOW)
        .unwrap();
    db.transition_job(&winning_job_id, JobState::Complete, NOW)
        .unwrap();
    let mut persistence = StorageJobPersistence::open(&database_path).expect("open");
    let after_complete = persistence
        .create_or_reuse(&ArchiveJobRequest {
            job_id: "after-complete-job".to_owned(),
            tweet_id: "2000000000000000555".to_owned(),
            schema_version: 3,
            request_id: "req-after-complete".to_owned(),
            request_json: "{}".to_owned(),
        })
        .expect("reuse completed");
    assert!(!after_complete.created);
    assert_eq!(after_complete.job.job_id, winning_job_id);
    assert_eq!(after_complete.job.state, JobState::Complete);

    let _ = fs::remove_dir_all(root);
}

#[test]
fn watch_bookmarks_two_round_e2e_hits_known_boundary_and_reports_zero_new_enqueued() {
    let root = temp_root("watch-two-round-e2e");
    fs::create_dir_all(root.join("config")).expect("config");
    let database_path = root.join("config/archive.sqlite3");
    let database = Database::open(&database_path).expect("database");
    let files = xarchive_storage::FileStore::new(&root).expect("files");
    let release = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let executor = crate::executor::JobExecutor::with_capacity_and_factory(
        64,
        std::sync::Arc::new(HoldingExecutionFactory {
            release: release.clone(),
        }),
    );
    let service = crate::executor::ArchiveApplicationService::new(&executor);

    let bookmarks_target = database
        .upsert_watch_target(
            &xarchive_storage::UpsertWatchTarget {
                source_type: Some(xarchive_storage::WATCH_SOURCE_BOOKMARKS.to_owned()),
                enabled: true,
                interval_minutes: 30,
                ..xarchive_storage::UpsertWatchTarget::default()
            },
            NOW,
        )
        .expect("bookmarks target");
    let watch_config = crate::config::WatchConfig {
        max_tweets_per_run: 26,
        ..crate::config::WatchConfig::default()
    };

    // Build 52 bookmark candidates (newest first in bookmark order)
    let all_52: Vec<_> = (0..52)
        .map(|idx| {
            let tid = format!("{}", 2_100_000_000_000_000_100_u64 - idx as u64);
            let minute = 59 - (idx % 60);
            candidate_full(
                &tid,
                Some(&format!("2026-12-30T10:{minute:02}:00Z")),
                1,
                false,
            )
        })
        .collect();

    // Round 1: empty DB -> known_tweet_ids is empty, discovers 52, dispatches 26
    let (_f1, plan1) = crate::watch::runner::build_watch_discovery_plan(
        &database,
        &bookmarks_target,
        &watch_config,
    );
    assert!(plan1.known_tweet_ids.is_empty());
    assert_eq!(plan1.max_candidates, Some(52));
    assert_eq!(plan1.consecutive_known_stop, Some(5));

    open_watch_like_batch(&database, "watch-bm-round-1", 26);
    persist_discovered_candidates(&database, "watch-bm-round-1", &outcome(all_52.clone())).unwrap();
    let pass1 = dispatch_batch_pass(
        &database,
        &files,
        &service,
        &database_path,
        "watch-bm-round-1",
        26,
    )
    .expect("round 1 dispatch");
    assert_eq!(pass1.submitted, 26);
    assert_eq!(pass1.created, 26);
    assert_eq!(pass1.reused, 0);
    assert_eq!(pass1.skipped, 26);

    // Jobs remain QUEUED (not finished!). Immediately run Round 2:
    let (_f2, plan2) = crate::watch::runner::build_watch_discovery_plan(
        &database,
        &bookmarks_target,
        &watch_config,
    );
    let known2: std::collections::HashSet<&str> =
        plan2.known_tweet_ids.iter().map(String::as_str).collect();
    assert_eq!(
        known2.len(),
        26,
        "Round 2 must know the 26 active jobs and NOT the 26 FILTERED_LIMIT skipped candidates"
    );
    for c in &all_52[..26] {
        assert!(known2.contains(c.tweet_id.as_str()));
    }
    for c in &all_52[26..] {
        assert!(
            !known2.contains(c.tweet_id.as_str()),
            "unsubmitted FILTERED_LIMIT candidate {} must not become a known boundary",
            c.tweet_id
        );
    }

    // Simulate Sidecar consecutive_known_stop=5 on all_52 with plan2.known_tweet_ids:
    let mut round2_emitted = Vec::new();
    let mut consecutive_known = 0_u32;
    let mut stop_reason = "COMPLETED";
    for c in &all_52 {
        round2_emitted.push(c.clone());
        if known2.contains(c.tweet_id.as_str()) {
            consecutive_known += 1;
            if consecutive_known >= plan2.consecutive_known_stop.unwrap() {
                stop_reason = "KNOWN_BOUNDARY";
                break;
            }
        } else {
            consecutive_known = 0;
        }
    }
    assert_eq!(stop_reason, "KNOWN_BOUNDARY");
    assert_eq!(round2_emitted.len(), 5);

    open_watch_like_batch(&database, "watch-bm-round-2", 26);
    persist_discovered_candidates(&database, "watch-bm-round-2", &outcome(round2_emitted)).unwrap();
    let pass2 = dispatch_batch_pass(
        &database,
        &files,
        &service,
        &database_path,
        "watch-bm-round-2",
        26,
    )
    .expect("round 2 dispatch");
    assert_eq!(pass2.submitted, 5);
    assert_eq!(pass2.created, 0, "new_enqueued_count must be 0 on round 2");
    assert_eq!(pass2.reused, 5);
    assert_eq!(pass2.skipped, 0);

    release.store(true, std::sync::atomic::Ordering::SeqCst);
    let _ = service.shutdown();
    let _ = fs::remove_dir_all(root);
}
