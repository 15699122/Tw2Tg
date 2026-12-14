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
use crate::executor::{ArchiveApplicationService, ExecutorError, JobPersistence};
use std::path::PathBuf;
use xarchive_protocol::{BrowserRequest, BrowserResponse, PROTOCOL_VERSION};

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
            | BrowserRequest::AccountBatchDiscoveryFailed { request_id, .. }
            | BrowserRequest::QueryAccountSummary { request_id, .. }
            | BrowserRequest::ListCommonTags { request_id, .. } => request_id.clone(),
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
            BrowserRequest::QueryAccountSummary {
                protocol_version: _,
                request_id,
                username,
            } => self.handle_query_account_summary(request_id, username),
            BrowserRequest::ListCommonTags {
                protocol_version: _,
                request_id,
                limit,
            } => self.handle_list_common_tags(request_id, limit),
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

mod account_batch;
mod archive;
#[cfg(test)]
mod tests;
