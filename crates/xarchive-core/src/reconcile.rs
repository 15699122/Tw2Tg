//! Cross-provider reconciliation domain models and `RemoteChannelProvider`
//! abstraction (Tw2TG v0.5.0 Batch 2).
//!
//! Keeping these types in `xarchive-core` ensures that both the Desktop
//! `result.json` provider and future MTProto (`mtproto_takeout`) providers
//! share the exact same contract with the reconciliation engine and frontend.

use std::fmt;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

pub const PROVIDER_TYPE_DESKTOP_RESULT_JSON: &str = "desktop_result_json";
pub const PROVIDER_TYPE_MTPROTO_TAKEOUT: &str = "mtproto_takeout";

pub const ISSUE_TYPE_MISSING: &str = "missing";
pub const ISSUE_TYPE_PARTIAL_ALBUM: &str = "partial_album";
pub const ISSUE_TYPE_DUPLICATE: &str = "duplicate";
pub const ISSUE_TYPE_ORPHAN_REMOTE: &str = "orphan_remote";
pub const ISSUE_TYPE_MISSING_LOCAL: &str = "missing_local";

pub const ISSUE_RESOLUTION_OPEN: &str = "open";
pub const ISSUE_RESOLUTION_QUEUED_RETRY: &str = "queued_retry";
pub const ISSUE_RESOLUTION_RESOLVED: &str = "resolved";
pub const ISSUE_RESOLUTION_IGNORED: &str = "ignored";

/// Errors returned by `RemoteChannelProvider` implementations and the
/// reconciliation engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReconcileError {
    Io(String),
    Parse(String),
    ChatIdMismatch { expected: String, actual: String },
    ChannelNotFound { expected: String },
    UnsupportedFormat(String),
    Storage(String),
    InvalidInput(String),
}

impl fmt::Display for ReconcileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(message) => write!(f, "reconcile I/O error: {message}"),
            Self::Parse(message) => write!(f, "reconcile parse error: {message}"),
            Self::ChatIdMismatch { expected, actual } => write!(
                f,
                "channel chat_id mismatch: expected `{expected}`, but remote snapshot is for `{actual}`"
            ),
            Self::ChannelNotFound { expected } => write!(
                f,
                "target channel `{expected}` was not found in the remote export"
            ),
            Self::UnsupportedFormat(message) => {
                write!(f, "unsupported remote export format: {message}")
            }
            Self::Storage(message) => write!(f, "reconcile storage error: {message}"),
            Self::InvalidInput(message) => write!(f, "invalid reconcile input: {message}"),
        }
    }
}

impl std::error::Error for ReconcileError {}

/// Time or message-ID scope covered by a remote channel snapshot.
///
/// `Full` permits detecting remotely deleted messages and missing tweets across
/// the whole history. `Partial` restricts deletion/missing detection strictly
/// to messages and tweets within the declared bounds so historical records are
/// never falsely marked `deleted_remote`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ReconcileScope {
    #[default]
    Full,
    Partial {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(type = "number | null")]
        min_date_unix: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(type = "number | null")]
        max_date_unix: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(type = "number | null")]
        min_message_id: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(type = "number | null")]
        max_message_id: Option<i64>,
    },
}

impl ReconcileScope {
    pub fn is_full(&self) -> bool {
        matches!(self, Self::Full)
    }

    /// Check whether a message with the given `message_id` and optional Unix
    /// timestamp falls inside this scope.
    pub fn contains_message(&self, message_id: i64, date_unix: Option<i64>) -> bool {
        match self {
            Self::Full => true,
            Self::Partial {
                min_date_unix,
                max_date_unix,
                min_message_id,
                max_message_id,
            } => {
                if let Some(min_id) = min_message_id
                    && message_id < *min_id
                {
                    return false;
                }
                if let Some(max_id) = max_message_id
                    && message_id > *max_id
                {
                    return false;
                }
                if min_date_unix.is_some() || max_date_unix.is_some() {
                    let Some(ts) = date_unix else {
                        return false;
                    };
                    if let Some(min_ts) = min_date_unix
                        && ts < *min_ts
                    {
                        return false;
                    }
                    if let Some(max_ts) = max_date_unix
                        && ts > *max_ts
                    {
                        return false;
                    }
                }
                true
            }
        }
    }

    /// Check whether a timestamp (e.g. a tweet's `archived_at` Unix seconds)
    /// falls inside this scope. If only `message_id` bounds exist on a
    /// `Partial` scope, an undelivered tweet has no `message_id`, so it is
    /// excluded from `missing` reporting.
    pub fn contains_timestamp(&self, date_unix: Option<i64>) -> bool {
        match self {
            Self::Full => true,
            Self::Partial {
                min_date_unix,
                max_date_unix,
                ..
            } => {
                if min_date_unix.is_none() && max_date_unix.is_none() {
                    return false;
                }
                let Some(ts) = date_unix else {
                    return false;
                };
                if let Some(min_ts) = min_date_unix
                    && ts < *min_ts
                {
                    return false;
                }
                if let Some(max_ts) = max_date_unix
                    && ts > *max_ts
                {
                    return false;
                }
                true
            }
        }
    }
}

/// Normalized representation of one message observed in a remote Telegram
/// channel, independent of whether it came from Desktop `result.json` or
/// MTProto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteChannelMessage {
    pub message_id: i64,
    pub date_unix: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_id: Option<String>,
    /// Native Telegram `grouped_id` (populated by MTProto; `None` in Desktop
    /// `result.json` until heuristic grouping runs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grouped_id: Option<String>,
    pub has_media: bool,
    /// `"photo" | "video" | "document" | "animation" | "other"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_seconds: Option<i64>,
    #[serde(default)]
    pub extracted_tweet_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_excerpt: Option<String>,
    pub is_empty_caption: bool,
}

/// Provider-agnostic snapshot of a remote Telegram channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteChannelSnapshot {
    pub provider_type: String,
    pub source_label: String,
    /// Normalized Bot API channel `chat_id` (e.g. `"-1001234567890"`).
    pub channel_chat_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel_title: Option<String>,
    pub scope: ReconcileScope,
    pub messages: Vec<RemoteChannelMessage>,
}

/// Abstraction for loading a remote Telegram channel snapshot.
///
/// Batch 2 implements `DesktopResultJsonProvider`; future batches can add
/// `MtprotoTakeoutProvider` without changing the reconciliation engine or UI.
pub trait RemoteChannelProvider {
    fn provider_type(&self) -> &'static str;
    fn load_snapshot(&self) -> Result<RemoteChannelSnapshot, ReconcileError>;
}

/// Execution options for a reconciliation run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReconcileOptions {
    pub expected_chat_id: String,
    #[serde(default)]
    pub scope: ReconcileScope,
    #[serde(default)]
    pub include_local_disk_check: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archive_root: Option<PathBuf>,
    #[serde(default)]
    pub dry_run: bool,
    #[serde(default)]
    pub allow_chat_id_mismatch: bool,
}

/// One structured discrepancy discovered during reconciliation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
pub struct ReconcileIssueItem {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "number | null")]
    pub id: Option<i64>,
    pub issue_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tweet_id: Option<String>,
    pub chat_id: String,
    #[ts(type = "Record<string, unknown> | null")]
    pub payload: serde_json::Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution: Option<String>,
}

/// Summary and full issue list produced by one reconciliation run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
pub struct ReconcileReport {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "number | null")]
    pub run_id: Option<i64>,
    pub chat_id: String,
    pub provider_type: String,
    pub source_label: String,
    pub dry_run: bool,
    pub scope: ReconcileScope,
    #[ts(type = "number")]
    pub remote_messages_scanned: usize,
    #[ts(type = "number")]
    pub missing_count: usize,
    #[ts(type = "number")]
    pub partial_count: usize,
    #[ts(type = "number")]
    pub duplicate_count: usize,
    #[ts(type = "number")]
    pub orphan_count: usize,
    #[ts(type = "number")]
    pub missing_local_count: usize,
    #[ts(type = "number")]
    pub legacy_tweets_backfilled: usize,
    #[ts(type = "number")]
    pub deliveries_backfilled: usize,
    #[ts(type = "number")]
    pub deliveries_marked_deleted: usize,
    pub created_at: String,
    pub issues: Vec<ReconcileIssueItem>,
}

/// Actionable retry item extracted from `missing` / `partial_album` issues for
/// Batch 3 retry queue integration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
pub struct ReconcileRetryCandidate {
    #[ts(type = "number")]
    pub issue_id: i64,
    pub issue_type: String,
    pub tweet_id: String,
    pub chat_id: String,
    #[ts(type = "Array<number>")]
    pub missing_media_asset_ids: Vec<i64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_scope_filters_by_date_and_message_id() {
        let scope = ReconcileScope::Partial {
            min_date_unix: Some(1_700_000_000),
            max_date_unix: Some(1_700_086_400),
            min_message_id: Some(100),
            max_message_id: Some(200),
        };
        assert!(scope.contains_message(150, Some(1_700_010_000)));
        assert!(!scope.contains_message(99, Some(1_700_010_000)));
        assert!(!scope.contains_message(150, Some(1_699_999_999)));
        assert!(!scope.contains_message(150, None));
        assert!(scope.contains_timestamp(Some(1_700_010_000)));
        assert!(!scope.contains_timestamp(Some(1_600_000_000)));
    }
}
