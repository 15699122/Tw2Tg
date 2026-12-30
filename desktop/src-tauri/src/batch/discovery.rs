//! Durable batch discovery: candidate persistence and run-state recording.
//!
//! Split out of `batch.rs` without changing behaviour. The invariants that
//! keep discovery honest:
//!
//! * re-running discovery for the same batch is idempotent — `tweet_id` is
//!   unique per batch and existing rows keep their state, so a re-run never
//!   resurrects an archived or cancelled Tweet;
//! * the stable identity is the first candidate that actually carries a user
//!   id; a username is only ever a display aid;
//! * a cancelled or externally stopped batch records PAUSED/CANCELLED instead
//!   of a failure, so a restart can tell the two apart;
//! * persisted error codes and messages stay bounded because the batch row is
//!   user-visible.

use std::time::Duration;

use xarchive_sidecar_supervisor::SidecarSupervisor;
use xarchive_storage::{AccountBatchSummary, Database, NewBatchCandidate};

use crate::executor::CancellationToken;
use crate::production::{DiscoveryOutcome, DiscoveryRequest, execute_v2_discovery};

use super::{storage_error, truncate_message};

pub(crate) const SKIP_ALREADY_ARCHIVED: &str = "ALREADY_ARCHIVED";
pub(crate) const SKIP_REPOST: &str = "FILTERED_REPOST";
pub(crate) const SKIP_NO_MEDIA: &str = "FILTERED_NO_MEDIA";
pub(crate) const SKIP_BEFORE_RANGE: &str = "FILTERED_BEFORE_RANGE";
pub(crate) const SKIP_AFTER_RANGE: &str = "FILTERED_AFTER_RANGE";
pub(crate) const SKIP_BEYOND_LIMIT: &str = "FILTERED_LIMIT";

/// Durable result of one discovery run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DiscoverySummary {
    /// Candidate count reported by the worker's `discovery_completed` event.
    pub(crate) candidates_found: u64,
    /// Candidates that were newly persisted by this run.
    pub(crate) inserted: u64,
    /// Stable X user id bound to the batch, when discovery exposed one.
    pub(crate) user_id: Option<String>,
    /// Profile username observed during discovery.
    pub(crate) username: Option<String>,
    /// Structured discovery diagnostics emitted by the sidecar worker.
    pub(crate) stats: Option<xarchive_protocol::DiscoveryStats>,
}

/// Returns `Some(stop_reason)` if `stats` indicates an abnormal empty/failed
/// termination that must never be silently recorded as a clean success.
pub(crate) fn abnormal_empty_stop_reason(
    stats: Option<&xarchive_protocol::DiscoveryStats>,
) -> Option<&str> {
    let reason = stats?.stop_reason.as_str();
    match reason {
        "AUTH_REQUIRED" | "RATE_LIMITED" | "EXTRACTOR_NO_OUTPUT" | "PARSE_FAILED" => Some(reason),
        _ => None,
    }
}

pub(crate) fn format_discovery_stats_summary(
    batch_id: &str,
    candidates_found: u64,
    stats: Option<&xarchive_protocol::DiscoveryStats>,
) -> String {
    match stats {
        Some(stats) => format!(
            "discovery_summary: batch_id={batch_id}, candidates_found={candidates_found}, stop_reason={}, raw_records={}, parsed_records={}, rejected_records={}, filtered_records={}, emitted_candidates={}",
            stats.stop_reason,
            stats.raw_records,
            stats.parsed_records,
            stats.rejected_records,
            stats.filtered_records,
            stats.emitted_candidates
        ),
        None => format!(
            "discovery_summary: batch_id={batch_id}, candidates_found={candidates_found}, stop_reason=UNKNOWN"
        ),
    }
}

/// Build the discovery request for one persisted batch.
pub(crate) fn discovery_request(batch: &AccountBatchSummary) -> DiscoveryRequest {
    DiscoveryRequest {
        batch_id: batch.id.clone(),
        request_id: format!("batch-discovery-{}", batch.id),
        profile_url: batch.profile_url.clone(),
        browser: batch.browser.clone(),
        profile: batch.profile.clone(),
        cookies_file: None,
        stop_after_tweet_id: None,
        stop_before_created_at: None,
        known_tweet_ids: Vec::new(),
        consecutive_known_stop: None,
        max_candidates: None,
        max_new_candidates: None,
    }
}

/// Map one sidecar candidate onto its durable row.
pub(crate) fn candidate_record(
    candidate: &xarchive_protocol::DiscoveryCandidate,
) -> NewBatchCandidate {
    NewBatchCandidate {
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
    }
}

/// Persist one discovery outcome as batch candidates.
///
/// Re-running discovery for the same batch is idempotent: `tweet_id` is unique
/// per batch, and existing candidates keep their state so a re-run never
/// resurrects an archived or cancelled Tweet.
pub(crate) fn persist_discovered_candidates(
    database: &Database,
    batch_id: &str,
    outcome: &DiscoveryOutcome,
) -> Result<DiscoverySummary, String> {
    let records = outcome
        .candidates
        .iter()
        .map(candidate_record)
        .collect::<Vec<_>>();
    let inserted = database
        .insert_batch_candidates(batch_id, &records)
        .map_err(|error| storage_error("failed to persist discovery candidates", error))?;

    // The stable identity is the first candidate that actually carries one; a
    // username is only ever a display aid for the batch.
    let user_id = outcome
        .candidates
        .iter()
        .find_map(|candidate| candidate.user_id.clone());
    let username = outcome
        .candidates
        .iter()
        .find_map(|candidate| candidate.username.clone());
    if user_id.is_some() || username.is_some() {
        database
            .resolve_account_batch_identity(batch_id, user_id.as_deref(), username.as_deref())
            .map_err(|error| storage_error("failed to bind batch identity", error))?;
    }

    Ok(DiscoverySummary {
        candidates_found: outcome.candidates_found,
        inserted,
        user_id,
        username,
        stats: outcome.stats.clone(),
    })
}

/// Run discovery for one batch and persist the result.
///
/// Discovery state is durable so a restart can tell "never discovered" from
/// "discovery failed"; a failure records the sidecar error code and message on
/// the batch itself for the UI.
pub(crate) fn run_account_discovery(
    database: &Database,
    supervisor: &mut SidecarSupervisor,
    request: &DiscoveryRequest,
    cancellation: &CancellationToken,
    timeout: Duration,
) -> Result<DiscoverySummary, String> {
    if cancellation.is_cancelled() {
        let discovery_state = database
            .account_batch_state(&request.batch_id)
            .ok()
            .flatten()
            .as_deref()
            .and_then(|state| match state {
                "PAUSED" => Some("PAUSED"),
                "CANCELLED" => Some("CANCELLED"),
                _ => None,
            })
            .unwrap_or("PENDING");
        database
            .set_account_batch_discovery_state(&request.batch_id, discovery_state)
            .map_err(|error| {
                storage_error("failed to preserve cancelled discovery state", error)
            })?;
        return Err("account discovery cancelled before start".to_owned());
    }
    database
        .set_account_batch_discovery_state(&request.batch_id, "RUNNING")
        .map_err(|error| storage_error("failed to start discovery", error))?;

    let cookies_guard = crate::runtime_cookies::resolve_cookies_file(Some(database));
    let cookie_source = cookies_guard
        .as_ref()
        .map(|guard| guard.source().as_str())
        .unwrap_or("browser");
    let resolved_path = cookies_guard.as_ref().and_then(|guard| guard.path_string());
    crate::runtime_cookies::diagnostic_log(
        crate::config::LogLevel::Info,
        &format!(
            "discovery: batch_id={}, cookie_source={cookie_source}, using_cookies_file={}",
            request.batch_id,
            resolved_path.is_some()
        ),
    );
    let effective_request;
    let request = if let Some(path) = resolved_path {
        effective_request = DiscoveryRequest {
            batch_id: request.batch_id.clone(),
            request_id: request.request_id.clone(),
            profile_url: request.profile_url.clone(),
            browser: request.browser.clone(),
            profile: request.profile.clone(),
            cookies_file: request.cookies_file.clone().or(Some(path)),
            stop_after_tweet_id: request.stop_after_tweet_id.clone(),
            stop_before_created_at: request.stop_before_created_at.clone(),
            known_tweet_ids: request.known_tweet_ids.clone(),
            consecutive_known_stop: request.consecutive_known_stop,
            max_candidates: request.max_candidates,
            max_new_candidates: request.max_new_candidates,
        };
        &effective_request
    } else {
        request
    };

    let is_virtual_batch = database
        .account_batch(&request.batch_id)
        .ok()
        .flatten()
        .is_some_and(|batch| xarchive_protocol::is_virtual_batch_handle(&batch.username));
    let mut inserted = 0_u64;
    let mut discovered_user_id = None;
    let mut discovered_username = None;
    let outcome =
        match execute_v2_discovery(supervisor, request, cancellation, timeout, |candidate| {
            let record = candidate_record(candidate);
            inserted += database
                .insert_batch_candidates(&request.batch_id, std::slice::from_ref(&record))
                .map_err(|error| storage_error("failed to persist discovered candidate", error))?;
            if !is_virtual_batch {
                if discovered_user_id.is_none() {
                    discovered_user_id = candidate.user_id.clone();
                }
                if discovered_username.is_none() {
                    discovered_username = candidate.username.clone();
                }
                if candidate.user_id.is_some() || candidate.username.is_some() {
                    database
                        .resolve_account_batch_identity(
                            &request.batch_id,
                            candidate.user_id.as_deref(),
                            candidate.username.as_deref(),
                        )
                        .map_err(|error| storage_error("failed to bind batch identity", error))?;
                }
            }
            Ok(())
        }) {
            Ok(outcome) => outcome,
            Err(error) => {
                let stopped_state = database
                    .account_batch_state(&request.batch_id)
                    .ok()
                    .flatten()
                    .and_then(|state| match state.as_str() {
                        "PAUSED" => Some("PAUSED"),
                        "CANCELLED" => Some("CANCELLED"),
                        _ => None,
                    });
                if cancellation.is_cancelled() || stopped_state.is_some() {
                    let discovery_state = stopped_state.unwrap_or("PENDING");
                    let _ = database
                        .set_account_batch_discovery_state(&request.batch_id, discovery_state);
                    return Err(error);
                }
                let code = discovery_error_code(&error);
                let stripped = error
                    .strip_prefix(&format!("{code}:"))
                    .map(str::trim_start)
                    .unwrap_or(&error);
                let message = truncate_message(stripped);
                database
                    .set_account_batch_error(&request.batch_id, Some(&code), Some(&message))
                    .map_err(|storage| {
                        storage_error("failed to record discovery error", storage)
                    })?;
                database
                    .set_account_batch_discovery_state(&request.batch_id, "FAILED")
                    .map_err(|storage| {
                        storage_error("failed to record discovery failure", storage)
                    })?;
                database
                    .set_account_batch_state(&request.batch_id, "FAILED")
                    .map_err(|storage| storage_error("failed to record batch failure", storage))?;
                return Err(error);
            }
        };

    let batch_state = database
        .account_batch_state(&request.batch_id)
        .map_err(|error| storage_error("failed to read batch state after discovery", error))?;
    if batch_state.as_deref() != Some("ACTIVE") {
        let discovery_state = match batch_state.as_deref() {
            Some("PAUSED") => "PAUSED",
            Some("CANCELLED") => "CANCELLED",
            _ => "PENDING",
        };
        database
            .set_account_batch_discovery_state(&request.batch_id, discovery_state)
            .map_err(|error| storage_error("failed to preserve stopped discovery state", error))?;
        return Err("account discovery stopped before completion".to_owned());
    }
    crate::runtime_cookies::diagnostic_log(
        crate::config::LogLevel::Info,
        &format_discovery_stats_summary(
            &request.batch_id,
            outcome.candidates_found,
            outcome.stats.as_ref(),
        ),
    );
    if outcome.candidates_found == 0
        && let Some(abnormal_code) = abnormal_empty_stop_reason(outcome.stats.as_ref())
    {
        let message = truncate_message(&format!(
            "discovery completed with 0 candidates due to {abnormal_code}"
        ));
        database
            .set_account_batch_error(&request.batch_id, Some(abnormal_code), Some(&message))
            .map_err(|storage| storage_error("failed to record discovery error", storage))?;
        database
            .set_account_batch_discovery_state(&request.batch_id, "FAILED")
            .map_err(|storage| storage_error("failed to record discovery failure", storage))?;
        database
            .set_account_batch_state(&request.batch_id, "FAILED")
            .map_err(|storage| storage_error("failed to record batch failure", storage))?;
        return Err(format!("{abnormal_code}: {message}"));
    }

    database
        .set_account_batch_error(&request.batch_id, None, None)
        .map_err(|error| storage_error("failed to clear discovery error", error))?;
    database
        .set_account_batch_discovery_state(&request.batch_id, "COMPLETED")
        .map_err(|error| storage_error("failed to complete discovery", error))?;
    Ok(DiscoverySummary {
        candidates_found: outcome.candidates_found,
        inserted,
        user_id: discovered_user_id,
        username: discovered_username,
        stats: outcome.stats,
    })
}

/// Derive a bounded error code from a discovery failure message.
///
/// The protocol allows at most 64 characters for `error_code`, so a message
/// that does not start with a code-shaped token falls back to a stable code.
pub(in crate::batch) fn discovery_error_code(message: &str) -> String {
    let candidate = message.split(':').next().unwrap_or_default().trim();
    let code_shaped = !candidate.is_empty()
        && candidate.len() <= 64
        && candidate
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_');
    if code_shaped {
        candidate.to_owned()
    } else {
        "DISCOVERY_FAILED".to_owned()
    }
}
