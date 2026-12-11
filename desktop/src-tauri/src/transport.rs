//! Browser protocol transport adapter for the executor service.
//!
//! This module translates the browser Native Messaging / WebSocket protocol
//! into calls against the executor application service and job persistence.
//!
//! The Unix endpoint is registered by the Desktop runtime. The Windows Named
//! Pipe backend is a separate platform-specific implementation (roadmap E5,
//! Windows Owner) and must listen on
//! `xarchive_protocol::WINDOWS_PIPE_ENDPOINT` by default.
#![allow(dead_code)]
//! It preserves the browser `request_id` so the extension can match request
//! and response.
// `BrowserTransportAdapter` and its constructors are compiled on every
// platform, so `PathBuf` must be imported unconditionally. Only the
// Unix-specific socket helpers below need `Path`.
#[cfg(test)]
use crate::executor::StorageJobPersistence;
use crate::executor::{
    ArchiveApplicationService, ArchiveJobSubmissionAdapter, ExecutorError, JobPersistence,
};
use std::path::PathBuf;
use xarchive_protocol::{
    BrowserArchiveStatus, BrowserRequest, BrowserResponse, BrowserTweet, PROTOCOL_VERSION,
};

#[cfg(unix)]
mod unix;

// Compatibility re-exports: the Unix server moved to `transport/unix.rs`, but
// `crate::transport::DesktopTransportServer` and
// `crate::transport::transport_endpoint` are called from `runtime.rs` and
// `websocket_transport.rs`, so both paths keep resolving with their original
// `pub(crate)` reach.
#[cfg(unix)]
pub(crate) use unix::{DesktopTransportServer, transport_endpoint};

/// Transports one browser request through the executor application service.
pub(crate) struct BrowserTransportAdapter {
    service: ArchiveApplicationService,
    database_path: Option<PathBuf>,
    output_settings: xarchive_storage::BatchOutputSettings,
    uses_default_output_settings: bool,
    use_aria2: bool,
    tool_compatibility: crate::executor::ToolCompatibility,
}

impl BrowserTransportAdapter {
    pub(crate) fn new(service: ArchiveApplicationService) -> Self {
        Self {
            service,
            database_path: None,
            output_settings: xarchive_storage::BatchOutputSettings::default(),
            uses_default_output_settings: true,
            use_aria2: false,
            tool_compatibility: crate::executor::ToolCompatibility::default(),
        }
    }

    pub(crate) fn with_database_path(
        service: ArchiveApplicationService,
        database_path: PathBuf,
    ) -> Self {
        Self {
            service,
            database_path: Some(database_path),
            output_settings: xarchive_storage::BatchOutputSettings::default(),
            uses_default_output_settings: true,
            use_aria2: false,
            tool_compatibility: crate::executor::ToolCompatibility::default(),
        }
    }

    pub(crate) fn with_use_aria2(mut self, use_aria2: bool) -> Self {
        self.use_aria2 = use_aria2;
        self
    }

    pub(crate) fn with_tool_compatibility(
        mut self,
        tool_compatibility: crate::executor::ToolCompatibility,
    ) -> Self {
        self.tool_compatibility = tool_compatibility;
        self
    }

    pub(crate) fn with_output_settings(
        mut self,
        output_settings: xarchive_storage::BatchOutputSettings,
    ) -> Self {
        self.output_settings = output_settings;
        self.uses_default_output_settings = false;
        self
    }

    /// Handle one browser request and return the matching browser response.
    ///
    /// The browser `request_id` is preserved on success and included on
    /// failure so the extension can correlate the error with the original
    /// request.
    pub(crate) fn handle_request<P: JobPersistence>(
        &self,
        persistence: &mut P,
        request: BrowserRequest,
    ) -> BrowserResponse {
        let request_id = match &request {
            BrowserRequest::ArchiveRequest { request_id, .. }
            | BrowserRequest::QueryStatus { request_id, .. }
            | BrowserRequest::AccountBatchRequest { request_id, .. }
            | BrowserRequest::CookiesSnapshot { request_id, .. }
            | BrowserRequest::AccountBatchDiscoveryChunk { request_id, .. }
            | BrowserRequest::AccountBatchDiscoveryComplete { request_id, .. }
            | BrowserRequest::AccountBatchDiscoveryFailed { request_id, .. } => request_id.clone(),
        };
        if let Err(error) = request.validate() {
            return BrowserResponse::Error {
                protocol_version: PROTOCOL_VERSION,
                request_id: Some(request_id),
                error_code: "PROTOCOL_ERROR".to_owned(),
                error_message: error.to_string(),
                retryable: false,
            };
        }

        match request {
            BrowserRequest::ArchiveRequest {
                protocol_version: _,
                request_id,
                tweet,
            } => self.handle_archive_request(persistence, request_id, tweet),
            BrowserRequest::QueryStatus {
                protocol_version: _,
                request_id,
                tweet_ids,
            } => self.handle_query_status(persistence, request_id, tweet_ids),
            BrowserRequest::AccountBatchRequest {
                protocol_version: _,
                request_id,
                username,
                profile_url,
                cookies_txt,
                since,
                limit,
                include_reposts,
                media_kind,
            } => self.handle_account_batch_request(
                request_id,
                username,
                profile_url,
                cookies_txt,
                since,
                limit,
                include_reposts,
                media_kind,
            ),
            BrowserRequest::CookiesSnapshot {
                protocol_version: _,
                request_id,
                cookies_txt,
            } => {
                let has_cookies_txt = cookies_txt
                    .as_deref()
                    .is_some_and(|raw| !raw.trim().is_empty());
                let line_count = crate::runtime_cookies::cookie_line_count(cookies_txt.as_deref());
                crate::runtime_cookies::diagnostic_log(
                    crate::config::LogLevel::Info,
                    &format!(
                        "cookies_snapshot: request_id={request_id}, has_cookies_txt={has_cookies_txt}, cookie_count={line_count}"
                    ),
                );
                crate::runtime_cookies::set_runtime_cookies(cookies_txt);
                BrowserResponse::CookiesAccepted {
                    protocol_version: PROTOCOL_VERSION,
                    request_id,
                }
            }
            BrowserRequest::AccountBatchDiscoveryChunk {
                protocol_version: _,
                request_id,
                batch_id,
                candidates,
                has_more: _,
            } => self.handle_discovery_chunk(request_id, batch_id, candidates),
            BrowserRequest::AccountBatchDiscoveryComplete {
                protocol_version: _,
                request_id,
                batch_id,
                total_discovered,
                stopped_reason,
            } => self.handle_discovery_complete(
                request_id,
                batch_id,
                total_discovered,
                stopped_reason,
            ),
            BrowserRequest::AccountBatchDiscoveryFailed {
                protocol_version: _,
                request_id,
                batch_id,
                error_code,
                error_message,
            } => self.handle_discovery_failed(request_id, batch_id, error_code, error_message),
        }
    }

    fn handle_archive_request<P: JobPersistence>(
        &self,
        persistence: &mut P,
        request_id: String,
        tweet: BrowserTweet,
    ) -> BrowserResponse {
        let archive_request = crate::ArchiveTweetRequest {
            tweet,
            browser: None,
            profile: None,
        };

        let output_settings = match (&self.database_path, self.uses_default_output_settings) {
            (Some(database_path), true) => {
                let value = match xarchive_storage::Database::open(database_path)
                    .and_then(|database| database.get_setting("download.output_settings"))
                {
                    Ok(value) => value,
                    Err(error) => {
                        return error_response(
                            &request_id,
                            &ExecutorError::Persistence(error.to_string()),
                        );
                    }
                };
                match value {
                    Some(value) => match serde_json::from_str(&value) {
                        Ok(settings) => settings,
                        Err(error) => {
                            return error_response(
                                &request_id,
                                &ExecutorError::Persistence(format!(
                                    "invalid persisted output settings: {error}"
                                )),
                            );
                        }
                    },
                    None => self.output_settings.clone(),
                }
            }
            _ => self.output_settings.clone(),
        };

        let downloader_settings = match &self.database_path {
            Some(path) => match xarchive_storage::Database::open(path)
                .and_then(|database| database.get_setting("download.downloader_arguments"))
            {
                Ok(Some(raw)) => match serde_json::from_str::<serde_json::Value>(&raw) {
                    Ok(value) => value,
                    Err(_) => {
                        return error_response(
                            &request_id,
                            &ExecutorError::Persistence(
                                "invalid persisted downloader settings".into(),
                            ),
                        );
                    }
                },
                Ok(None) => serde_json::json!({"gallery_dl_json":"[]","aria2_json":"[]"}),
                Err(_) => {
                    return error_response(
                        &request_id,
                        &ExecutorError::Persistence("downloader settings unavailable".into()),
                    );
                }
            },
            None => serde_json::json!({"gallery_dl_json":"[]","aria2_json":"[]"}),
        };
        let settings: crate::commands::settings::DownloaderSettingsForTransport =
            match serde_json::from_value(downloader_settings) {
                Ok(settings) => settings,
                Err(_) => {
                    return error_response(
                        &request_id,
                        &ExecutorError::Persistence("invalid persisted downloader settings".into()),
                    );
                }
            };
        let argument_snapshot =
            match crate::commands::settings::validate_transport_downloader_settings(
                settings,
                self.use_aria2,
                self.tool_compatibility.clone(),
            ) {
                Ok(snapshot) => snapshot,
                Err(_) => {
                    return error_response(
                        &request_id,
                        &ExecutorError::Persistence(
                            "persisted downloader settings rejected by policy".into(),
                        ),
                    );
                }
            };

        let metadata_output = match &self.database_path {
            Some(path) if self.uses_default_output_settings => {
                match xarchive_storage::Database::open(path)
                    .map_err(|e| e.to_string())
                    .and_then(|db| crate::executor::MetadataOutputSettings::read(&db))
                {
                    Ok(settings) => settings,
                    Err(error) => {
                        return error_response(&request_id, &ExecutorError::Persistence(error));
                    }
                }
            }
            _ => None,
        };
        let prepared = if let Some(settings) = metadata_output {
            ArchiveJobSubmissionAdapter.prepare_with_metadata_settings(
                &archive_request,
                &now_iso(),
                settings,
                argument_snapshot,
            )
        } else {
            ArchiveJobSubmissionAdapter.prepare_with_downloader_settings(
                &archive_request,
                &now_iso(),
                output_settings,
                argument_snapshot,
            )
        };
        match prepared {
            Ok(mut job) => {
                job.request_id = request_id.clone();
                let result = match &self.database_path {
                    Some(database_path) => self.service.submit_and_schedule_persisted(
                        persistence,
                        job,
                        database_path.clone(),
                    ),
                    None => self.service.submit_persisted(persistence, job),
                };
                match result {
                    Ok(result) => BrowserResponse::ArchiveStatus {
                        protocol_version: PROTOCOL_VERSION,
                        request_id: request_id.clone(),
                        tweet_id: result.job.tweet_id.clone(),
                        job_id: Some(result.job.job_id.clone()),
                        state: result.job.state.as_str().to_owned(),
                        progress: None,
                    },
                    Err(error) => error_response(&request_id, &error),
                }
            }
            Err(error) => error_response(&request_id, &error),
        }
    }

    fn handle_query_status<P: JobPersistence>(
        &self,
        persistence: &mut P,
        request_id: String,
        tweet_ids: Vec<String>,
    ) -> BrowserResponse {
        let mut statuses = Vec::with_capacity(tweet_ids.len());

        for tweet_id in tweet_ids {
            let snapshot = match persistence.snapshot_for_tweet(&tweet_id) {
                Ok(Some(snapshot)) => Some(snapshot),
                Ok(None) => None,
                Err(_) => {
                    return BrowserResponse::Error {
                        protocol_version: PROTOCOL_VERSION,
                        request_id: Some(request_id.clone()),
                        error_code: "PERSISTENCE_ERROR".to_owned(),
                        error_message: format!("failed to read job for tweet {tweet_id}"),
                        retryable: true,
                    };
                }
            };

            statuses.push(match snapshot {
                Some(snapshot) => BrowserArchiveStatus {
                    tweet_id: snapshot.tweet_id,
                    job_id: Some(snapshot.job_id),
                    state: snapshot.state.as_str().to_owned(),
                    progress: None,
                },
                None => BrowserArchiveStatus {
                    tweet_id,
                    job_id: None,
                    state: "NOT_ARCHIVED".to_owned(),
                    progress: None,
                },
            });
        }

        BrowserResponse::ArchiveStatusBatch {
            protocol_version: PROTOCOL_VERSION,
            request_id,
            statuses,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn handle_account_batch_request(
        &self,
        request_id: String,
        username: String,
        profile_url: String,
        cookies_txt: Option<String>,
        since: Option<String>,
        limit: Option<u32>,
        include_reposts: Option<bool>,
        media_kind: Option<String>,
    ) -> BrowserResponse {
        let normalized_username = username.trim().trim_start_matches('@').to_owned();
        let has_cookies_txt = cookies_txt
            .as_deref()
            .is_some_and(|raw| !raw.trim().is_empty());
        let line_count = crate::runtime_cookies::cookie_line_count(cookies_txt.as_deref());
        crate::runtime_cookies::diagnostic_log(
            crate::config::LogLevel::Info,
            &format!(
                "account_batch_request: username=@{normalized_username}, has_cookies_txt={has_cookies_txt}, cookie_count={line_count}"
            ),
        );
        crate::runtime_cookies::set_runtime_cookies(cookies_txt);
        if let Some(database_path) = &self.database_path {
            let now = crate::runtime::timestamp_marker();
            let payload = serde_json::json!({
                "username": normalized_username,
                "profile_url": profile_url,
                "requested_at": now,
                "since": since,
                "limit": limit,
                "include_reposts": include_reposts,
                "media_kind": media_kind,
            });
            if let Ok(encoded) = serde_json::to_string(&payload)
                && let Err(error) =
                    xarchive_storage::Database::open(database_path).and_then(|database| {
                        database.set_setting("ui.pending_account_batch", &encoded, &now)
                    })
            {
                return BrowserResponse::Error {
                    protocol_version: PROTOCOL_VERSION,
                    request_id: Some(request_id),
                    error_code: "PERSISTENCE_ERROR".to_owned(),
                    error_message: format!("failed to queue account batch intent: {error}"),
                    retryable: true,
                };
            }
        }
        BrowserResponse::AccountBatchAccepted {
            protocol_version: PROTOCOL_VERSION,
            request_id,
            username: normalized_username,
            profile_url,
        }
    }

    fn handle_discovery_chunk(
        &self,
        request_id: String,
        batch_id: String,
        candidates: Vec<xarchive_protocol::BrowserDiscoveredCandidate>,
    ) -> BrowserResponse {
        let Some(database_path) = &self.database_path else {
            return BrowserResponse::Error {
                protocol_version: PROTOCOL_VERSION,
                request_id: Some(request_id),
                error_code: "PERSISTENCE_ERROR".to_owned(),
                error_message: "database unavailable for discovery chunk".to_owned(),
                retryable: false,
            };
        };
        let database = match xarchive_storage::Database::open(database_path) {
            Ok(database) => database,
            Err(error) => {
                return BrowserResponse::Error {
                    protocol_version: PROTOCOL_VERSION,
                    request_id: Some(request_id),
                    error_code: "PERSISTENCE_ERROR".to_owned(),
                    error_message: format!("failed to open database: {error}"),
                    retryable: true,
                };
            }
        };
        let records: Vec<xarchive_storage::NewBatchCandidate> = candidates
            .iter()
            .map(|candidate| xarchive_storage::NewBatchCandidate {
                tweet_id: candidate.tweet_id.clone(),
                url: candidate.url.clone(),
                created_at: candidate.created_at.clone(),
                tweet_type: candidate.tweet_type.clone(),
                is_repost: candidate.is_repost,
                has_media: candidate.has_media,
                media_count: u64::from(candidate.media_count),
                user_id: candidate.user_id.clone(),
                username: candidate.username.clone(),
                state: "PENDING".to_owned(),
                skip_reason: None,
            })
            .collect();
        let inserted = match database.insert_batch_candidates(&batch_id, &records) {
            Ok(count) => count,
            Err(error) => {
                return BrowserResponse::Error {
                    protocol_version: PROTOCOL_VERSION,
                    request_id: Some(request_id),
                    error_code: "PERSISTENCE_ERROR".to_owned(),
                    error_message: format!("failed to persist discovery chunk: {error}"),
                    retryable: true,
                };
            }
        };
        crate::runtime_cookies::cache_discovered_media_candidates(&candidates);
        let is_virtual_bookmarks = database
            .account_batch(&batch_id)
            .ok()
            .flatten()
            .is_some_and(|batch| xarchive_protocol::is_virtual_bookmarks_handle(&batch.username));
        if !is_virtual_bookmarks {
            let user_id = candidates.iter().find_map(|c| c.user_id.clone());
            let username = candidates.iter().find_map(|c| c.username.clone());
            if user_id.is_some() || username.is_some() {
                let _ = database.resolve_account_batch_identity(
                    &batch_id,
                    user_id.as_deref(),
                    username.as_deref(),
                );
            }
        }
        crate::runtime_cookies::diagnostic_log(
            crate::config::LogLevel::Info,
            &format!(
                "extension_discovery_chunk: batch_id={batch_id}, received={}, inserted={inserted}",
                candidates.len()
            ),
        );
        BrowserResponse::AccountBatchDiscoveryAck {
            protocol_version: PROTOCOL_VERSION,
            request_id,
            batch_id,
            accepted_count: inserted,
        }
    }

    fn handle_discovery_complete(
        &self,
        request_id: String,
        batch_id: String,
        total_discovered: u64,
        stopped_reason: String,
    ) -> BrowserResponse {
        let Some(database_path) = &self.database_path else {
            return BrowserResponse::Error {
                protocol_version: PROTOCOL_VERSION,
                request_id: Some(request_id),
                error_code: "PERSISTENCE_ERROR".to_owned(),
                error_message: "database unavailable for discovery completion".to_owned(),
                retryable: false,
            };
        };
        let mut database = match xarchive_storage::Database::open(database_path) {
            Ok(database) => database,
            Err(error) => {
                return BrowserResponse::Error {
                    protocol_version: PROTOCOL_VERSION,
                    request_id: Some(request_id),
                    error_code: "PERSISTENCE_ERROR".to_owned(),
                    error_message: format!("failed to open database: {error}"),
                    retryable: true,
                };
            }
        };
        let _ = database.set_account_batch_error(&batch_id, None, None);
        let next_discovery_state = if stopped_reason == "user_stopped" {
            "PAUSED"
        } else {
            "COMPLETED"
        };
        if let Err(error) =
            database.set_account_batch_discovery_state(&batch_id, next_discovery_state)
        {
            return BrowserResponse::Error {
                protocol_version: PROTOCOL_VERSION,
                request_id: Some(request_id),
                error_code: "PERSISTENCE_ERROR".to_owned(),
                error_message: format!("failed to complete discovery: {error}"),
                retryable: true,
            };
        }
        if stopped_reason == "user_stopped" {
            let _ = database.pause_account_batch(&batch_id);
        }
        crate::runtime_cookies::diagnostic_log(
            crate::config::LogLevel::Info,
            &format!(
                "extension_discovery_complete: batch_id={batch_id}, total_discovered={total_discovered}, stopped_reason={stopped_reason}"
            ),
        );
        BrowserResponse::AccountBatchDiscoveryAck {
            protocol_version: PROTOCOL_VERSION,
            request_id,
            batch_id,
            accepted_count: total_discovered,
        }
    }

    fn handle_discovery_failed(
        &self,
        request_id: String,
        batch_id: String,
        error_code: String,
        error_message: String,
    ) -> BrowserResponse {
        crate::runtime_cookies::diagnostic_log(
            crate::config::LogLevel::Warning,
            &format!(
                "extension_discovery_failed: batch_id={batch_id}, error_code={error_code}, error_message={error_message}"
            ),
        );
        let fallback_to_sidecar = matches!(
            error_code.as_str(),
            "EXTENSION_DISCOVERY_UNAVAILABLE" | "EXTENSION_NO_TAB" | "EXTENSION_NO_DATA"
        );
        if !fallback_to_sidecar
            && let Some(database_path) = &self.database_path
            && let Ok(database) = xarchive_storage::Database::open(database_path)
        {
            let _ = database.set_account_batch_error(
                &batch_id,
                Some(&error_code),
                Some(&error_message),
            );
            let _ = database.set_account_batch_discovery_state(&batch_id, "FAILED");
            let _ = database.set_account_batch_state(&batch_id, "FAILED");
        }
        BrowserResponse::AccountBatchDiscoveryAck {
            protocol_version: PROTOCOL_VERSION,
            request_id,
            batch_id,
            accepted_count: 0,
        }
    }
}

fn now_iso() -> String {
    // Browser submissions must be persisted with the real request time; the
    // job identity and metrics depend on it.
    crate::clock::now_iso()
}

fn error_response(request_id: &str, error: &ExecutorError) -> BrowserResponse {
    BrowserResponse::Error {
        protocol_version: PROTOCOL_VERSION,
        request_id: Some(request_id.to_owned()),
        error_code: error_error_code(error),
        error_message: error.to_string(),
        retryable: true,
    }
}

fn error_error_code(error: &ExecutorError) -> String {
    match error {
        ExecutorError::Closed => "EXECUTOR_CLOSED".to_owned(),
        ExecutorError::QueueFull => "EXECUTOR_QUEUE_FULL".to_owned(),
        ExecutorError::ResponseClosed => "EXECUTOR_RESPONSE_CLOSED".to_owned(),
        ExecutorError::UnknownJob(_) => "EXECUTOR_UNKNOWN_JOB".to_owned(),
        ExecutorError::InvalidTransition { .. } => "EXECUTOR_INVALID_TRANSITION".to_owned(),
        ExecutorError::Persistence(_) => "PERSISTENCE_ERROR".to_owned(),
        ExecutorError::Execution { error_code, .. } => error_code.clone(),
    }
}

#[cfg(test)]
mod tests {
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
            panic!("expected D1 persisted job");
        };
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
