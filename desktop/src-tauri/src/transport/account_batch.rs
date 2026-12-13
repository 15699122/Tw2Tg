use xarchive_protocol::{BrowserResponse, PROTOCOL_VERSION};

use super::BrowserTransportAdapter;

impl BrowserTransportAdapter {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn handle_account_batch_request(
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

    pub(super) fn handle_discovery_chunk(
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
        let is_virtual_batch = database
            .account_batch(&batch_id)
            .ok()
            .flatten()
            .is_some_and(|batch| xarchive_protocol::is_virtual_batch_handle(&batch.username));
        if !is_virtual_batch {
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

    pub(super) fn handle_discovery_complete(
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

    pub(super) fn handle_discovery_failed(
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
