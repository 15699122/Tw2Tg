//! Domain primitives shared by the Desktop application and future tooling.

mod job;
mod migration;
mod proxy;
mod reconcile;
mod record_exchange;
mod redaction;
mod reliability;
mod tags;

pub use job::{JobEvent, JobState, JobStateError, is_active_state, is_terminal_state};
pub use migration::{
    ALLOWED_MIGRATION_SETTING_KEYS, ARCHIVE_MIGRATION_DIR, ARCHIVE_MIGRATION_FILE,
    ARCHIVE_MIGRATION_MANIFEST_FILE, ARCHIVE_MIGRATION_MIN_COMPATIBLE_APP,
    ARCHIVE_MIGRATION_SCHEMA_VERSION, ARCHIVE_MIGRATION_SCHEMA_VERSION_V1,
    MIGRATION_EXCLUDED_SECRETS, MIGRATION_V2_INCLUDED_TABLES, MigrationAutoTagRuleRecord,
    MigrationKnownAccountRecord, MigrationManifest, MigrationMediaAssetRecord,
    MigrationMediaRecord, MigrationNetworkTimeouts, MigrationPayload, MigrationProxySettings,
    MigrationReconcileRunRecord, MigrationSettingEntry, MigrationSettings,
    MigrationSnapshotEnvelope, MigrationTagRecord, MigrationTelegramDeliveryRecord,
    MigrationTelegramSettings, MigrationTgDeliveryRecord, MigrationTweetRecord,
    MigrationUserNameRecord, MigrationUserRecord, MigrationWatchTargetRecord,
    is_allowed_migration_setting_key, is_forbidden_migration_secret, sanitize_proxy_for_migration,
};
pub use proxy::{
    ChildEnvironment, PROXY_ENVIRONMENT_KEYS, ProxyBypass, ProxyCandidate, ProxyDecision,
    ProxyMode, ProxyRequirement, ProxyResolution, ProxySource, child_proxy_environment,
    is_proxy_environment_key, proxy_requirement,
};
pub use reconcile::{
    ISSUE_RESOLUTION_IGNORED, ISSUE_RESOLUTION_OPEN, ISSUE_RESOLUTION_QUEUED_RETRY,
    ISSUE_RESOLUTION_RESOLVED, ISSUE_TYPE_DUPLICATE, ISSUE_TYPE_MISSING, ISSUE_TYPE_MISSING_LOCAL,
    ISSUE_TYPE_ORPHAN_REMOTE, ISSUE_TYPE_PARTIAL_ALBUM, PROVIDER_TYPE_DESKTOP_RESULT_JSON,
    PROVIDER_TYPE_MTPROTO_TAKEOUT, ReconcileError, ReconcileIssueItem, ReconcileOptions,
    ReconcileReport, ReconcileRetryCandidate, ReconcileScope, RemoteChannelMessage,
    RemoteChannelProvider, RemoteChannelSnapshot,
};
pub use record_exchange::{
    ARCHIVE_RECORDS_KIND, ArchiveRecord, ArchiveRecordsDocument, DOWNLOAD_RECORDS_KIND,
    DownloadRecord, DownloadRecordsDocument, RECORD_SCHEMA_VERSION, RecordExchangeError,
    RecordIdentity,
};
pub use redaction::{
    REDACTED, redact, redact_literals, redact_query_secrets, redact_url_credentials,
};
pub use reliability::{ErrorClass, RetryDecision, RetryPolicy, classify_error, decide_retry};
pub use tags::{TagInput, TagRule, evaluate_tags};

use serde::{Deserialize, Serialize};

/// Portable metadata written beside the original media files.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveMetadata {
    pub schema_version: u32,
    pub tweet_id: String,
    pub url: String,
    pub tweet_type: String,
    pub author: ArchiveAuthor,
    pub created_at: Option<String>,
    pub text: String,
    pub media: Vec<ArchiveMedia>,
    pub archived_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quoted_tweet: Option<ArchiveQuotedTweet>,
}

/// Reference data for a tweet quoted by the archived tweet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveQuotedTweet {
    pub tweet_id: String,
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Stable numeric X user id of the quoted tweet's author, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tweet_type: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveAuthor {
    pub user_id: Option<String>,
    pub username: Option<String>,
    pub display_name: Option<String>,
}

pub fn stable_user_directory_name(
    username: Option<&str>,
    display_name: Option<&str>,
    user_id: &str,
) -> String {
    let handle = username
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("unknown");
    let name = display_name
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("Unknown");
    format!(
        "@{} - {} [{}]",
        sanitize_component(handle),
        sanitize_component(name),
        sanitize_component(user_id)
    )
}

fn sanitize_component(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    for character in value.chars() {
        let allowed = !matches!(
            character,
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'
        ) && !character.is_control();
        output.push(if allowed { character } else { '_' });
    }
    let trimmed = output.trim().trim_end_matches('.');
    if trimmed.is_empty() {
        "_".into()
    } else {
        trimmed.chars().take(120).collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveMedia {
    pub index: u32,
    pub media_id: Option<String>,
    pub media_type: String,
    pub file: String,
    pub mime_type: Option<String>,
    pub size_bytes: u64,
    pub sha256: String,
}

impl ArchiveMedia {
    /// Validate the stable, one-based media identity shared by Storage,
    /// archive manifests, and Telegram ordering.
    pub fn validate(&self) -> Result<(), ArchiveMediaError> {
        if self.index == 0 {
            return Err(ArchiveMediaError::ZeroIndex);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveMediaError {
    ZeroIndex,
}

impl std::fmt::Display for ArchiveMediaError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ZeroIndex => formatter.write_str("media index must be one-based"),
        }
    }
}

impl std::error::Error for ArchiveMediaError {}

/// Stable identifier for an X post.
///
/// X identifiers are represented as strings so browser, JSON, JavaScript,
/// Python, and Rust never lose precision on large integers.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TweetId(String);

impl TweetId {
    pub fn new(value: impl Into<String>) -> Result<Self, TweetIdError> {
        let value = value.into();
        if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(TweetIdError);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TweetIdError;

impl std::fmt::Display for TweetIdError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("tweet_id must be a non-empty decimal string")
    }
}

impl std::error::Error for TweetIdError {}

/// Encode raw bytes as a lowercase hexadecimal string without depending on `LowerHex` on digest arrays.
pub fn encode_hex_lower(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_large_tweet_ids_as_strings() {
        let id = TweetId::new("1961234567890123456").expect("valid ID");
        assert_eq!(id.as_str(), "1961234567890123456");
    }

    #[test]
    fn rejects_non_decimal_ids() {
        assert!(TweetId::new("abc").is_err());
        assert!(TweetId::new("").is_err());
    }

    #[test]
    fn creates_stable_windows_safe_user_directory_names() {
        assert_eq!(
            stable_user_directory_name(Some("alice"), Some("Alice / One"), "123"),
            "@alice - Alice _ One [123]"
        );
        assert_eq!(
            stable_user_directory_name(None, None, "456"),
            "@unknown - Unknown [456]"
        );
    }
}
