//! Scheduled incremental polling (Watch mode) for tracked X/Twitter accounts.
//!
//! Watch reuses the existing account-batch discovery and dispatch pipeline
//! (`batch::discovery`, `batch::selection`, `batch::dispatch`), SQLite archive
//! deduplication ledger, proxy settings, and cookie resolution. It enforces
//! single-flight execution, jittered intervals, exponential backoff, queue
//! rate-limit pause cooperation, and automatic circuit-breaking on auth or
//! repeated failures.

use serde::{Deserialize, Serialize};
use xarchive_storage::{WatchRunRecord, WatchTargetRecord};

use crate::config::WatchConfig;

#[cfg(test)]
mod backfill_tests;
pub mod policy;
pub mod runner;
pub mod scheduler;
#[cfg(test)]
mod tests;

pub const WATCH_STATUS_CHANGED_EVENT: &str = "watch:status-changed";
pub const WATCH_RUN_COMPLETED_EVENT: &str = "watch:run-completed";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
pub struct WatchTargetDto {
    pub id: String,
    pub source_type: String,
    pub source_key: String,
    pub username: String,
    pub profile_url: String,
    pub enabled: bool,
    pub interval_minutes: u32,
    pub include_reposts: bool,
    pub include_without_media: bool,
    pub media_kind: Option<String>,
    pub tags: Vec<String>,
    pub browser: Option<String>,
    pub profile: Option<String>,
    pub last_seen_tweet_id: Option<String>,
    pub last_checked_at: Option<String>,
    pub next_run_at: Option<String>,
    pub consecutive_failures: u32,
    pub paused_reason: Option<String>,
    pub last_error_code: Option<String>,
    pub last_error_message: Option<String>,
    #[ts(type = "number")]
    pub last_new_count: u64,
    pub last_batch_id: Option<String>,
    pub backfill_mode: String,
    pub last_stop_reason: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<WatchTargetRecord> for WatchTargetDto {
    fn from(record: WatchTargetRecord) -> Self {
        Self {
            id: record.id,
            source_type: record.source_type,
            source_key: record.source_key,
            username: record.username,
            profile_url: record.profile_url,
            enabled: record.enabled,
            interval_minutes: record.interval_minutes,
            include_reposts: record.include_reposts,
            include_without_media: record.include_without_media,
            media_kind: record.media_kind,
            tags: record.tags,
            browser: record.browser,
            profile: record.profile,
            last_seen_tweet_id: record.last_seen_tweet_id,
            last_checked_at: record.last_checked_at,
            next_run_at: record.next_run_at,
            consecutive_failures: record.consecutive_failures,
            paused_reason: record.paused_reason,
            last_error_code: record.last_error_code,
            last_error_message: record.last_error_message,
            last_new_count: record.last_new_count,
            last_batch_id: record.last_batch_id,
            backfill_mode: record.backfill_mode,
            last_stop_reason: record.last_stop_reason,
            created_at: record.created_at,
            updated_at: record.updated_at,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
pub struct UpsertWatchTargetRequest {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub source_type: Option<String>,
    #[serde(default)]
    pub source_key: Option<String>,
    pub username: String,
    #[serde(default)]
    pub profile_url: Option<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub interval_minutes: Option<u32>,
    #[serde(default)]
    pub include_reposts: bool,
    #[serde(default)]
    pub include_without_media: bool,
    #[serde(default)]
    pub media_kind: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub browser: Option<String>,
    #[serde(default)]
    pub profile: Option<String>,
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
pub struct WatchRunDto {
    #[ts(type = "number")]
    pub id: i64,
    pub target_id: String,
    pub batch_id: Option<String>,
    pub trigger_kind: String,
    pub status: String,
    #[ts(type = "number")]
    pub discovered_count: u64,
    #[ts(type = "number")]
    pub new_enqueued_count: u64,
    #[ts(type = "number")]
    pub created_count: u64,
    #[ts(type = "number")]
    pub reused_count: u64,
    #[ts(type = "number")]
    pub skipped_count: u64,
    pub stop_reason: Option<String>,
    #[ts(type = "number | null")]
    pub raw_records: Option<u64>,
    #[ts(type = "number | null")]
    pub parsed_records: Option<u64>,
    #[ts(type = "number | null")]
    pub rejected_records: Option<u64>,
    #[ts(type = "number | null")]
    pub filtered_records: Option<u64>,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub started_at: String,
    pub finished_at: String,
}

impl From<WatchRunRecord> for WatchRunDto {
    fn from(record: WatchRunRecord) -> Self {
        Self {
            id: record.id,
            target_id: record.target_id,
            batch_id: record.batch_id,
            trigger_kind: record.trigger_kind,
            status: record.status,
            discovered_count: record.discovered_count,
            new_enqueued_count: record.new_enqueued_count,
            created_count: record.created_count,
            reused_count: record.reused_count,
            skipped_count: record.skipped_count,
            stop_reason: record.stop_reason,
            raw_records: record.raw_records,
            parsed_records: record.parsed_records,
            rejected_records: record.rejected_records,
            filtered_records: record.filtered_records,
            error_code: record.error_code,
            error_message: record.error_message,
            started_at: record.started_at,
            finished_at: record.finished_at,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
pub struct WatchRuntimeStatus {
    pub enabled: bool,
    /// `"disabled"` | `"idle"` | `"running"` | `"queue_paused"`.
    pub state: String,
    pub active_target_id: Option<String>,
    pub active_username: Option<String>,
    pub queue_paused: bool,
    pub queue_pause_reason: Option<String>,
    pub next_run_at: Option<String>,
    pub next_target_username: Option<String>,
    pub last_run_at: Option<String>,
    pub config: WatchConfig,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
pub struct WatchRunEvent {
    pub target_id: String,
    pub source_type: String,
    pub username: String,
    pub batch_id: Option<String>,
    pub trigger_kind: String,
    pub status: String,
    #[ts(type = "number")]
    pub discovered_count: u64,
    #[ts(type = "number")]
    pub new_enqueued: u64,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub needs_attention: bool,
    pub finished_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
pub struct TriggerWatchNowResult {
    pub accepted: bool,
    pub reason: Option<String>,
    pub target_id: String,
    pub username: String,
    pub run_event: Option<WatchRunEvent>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
pub struct RefreshWatchCookiesResult {
    /// `"refreshed"` | `"extension_offline"` | `"timed_out"` | `"empty_or_logged_out"`.
    pub status: String,
    #[ts(type = "number")]
    pub cookie_count: usize,
    pub has_auth_token: bool,
    pub resumed_target_ids: Vec<String>,
    pub triggered: bool,
    pub message: String,
}

pub use scheduler::WatchScheduler;
