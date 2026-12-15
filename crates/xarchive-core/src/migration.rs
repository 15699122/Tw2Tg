//! Self-contained archive-root migration snapshot contract.
//!
//! Pure data structures and sanitization helpers shared between storage and
//! desktop layers. No filesystem I/O, no SQLite, and **strictly no plaintext
//! credentials** (Bot Token, Cookies, proxy auth, aria2 RPC secret) may ever
//! appear in [`MigrationPayload`].

use serde::{Deserialize, Serialize};

/// Hidden subdirectory inside `<archive_root>` holding the migration snapshot.
pub const ARCHIVE_MIGRATION_DIR: &str = ".xarchive-migration";
/// Snapshot filename inside [`ARCHIVE_MIGRATION_DIR`].
pub const ARCHIVE_MIGRATION_FILE: &str = "xarchive-state.v1.json";
/// Current schema version for [`MigrationSnapshotEnvelope`].
pub const ARCHIVE_MIGRATION_SCHEMA_VERSION: u32 = 1;

/// Non-sensitive `settings_meta` keys permitted in a portable migration snapshot.
pub const ALLOWED_MIGRATION_SETTING_KEYS: &[&str] = &[
    "download.output_settings",
    "download.metadata_output.v4",
    "download.downloader_arguments",
    "download.migration.auto_sync",
    "ui.theme",
];

/// Returns `true` if a `settings_meta` key is explicitly allowlisted as
/// non-sensitive and safe to include in a migration snapshot.
pub fn is_allowed_migration_setting_key(key: &str) -> bool {
    ALLOWED_MIGRATION_SETTING_KEYS.contains(&key)
}

/// Strip embedded userinfo credentials and query parameters from a proxy URL
/// before persisting it into a portable migration snapshot.
///
/// For example `http://alice:s3cr3t@127.0.0.1:7890/?token=abc` becomes
/// `http://127.0.0.1:7890/`. Returns `None` for empty/blank values.
pub fn sanitize_proxy_for_migration(raw: Option<&str>) -> Option<String> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() {
        return None;
    }
    let without_fragment = trimmed.split('#').next().unwrap_or(trimmed);
    let without_query = without_fragment
        .split('?')
        .next()
        .unwrap_or(without_fragment);
    if let Some((scheme, rest)) = without_query.split_once("://") {
        let authority_end = rest.find('/').unwrap_or(rest.len());
        let authority = &rest[..authority_end];
        let path = &rest[authority_end..];
        let host_port = authority
            .rsplit_once('@')
            .map(|(_, host)| host)
            .unwrap_or(authority)
            .trim();
        if host_port.is_empty() {
            return None;
        }
        Some(format!("{scheme}://{host_port}{path}"))
    } else {
        let host_port = without_query
            .rsplit_once('@')
            .map(|(_, host)| host)
            .unwrap_or(without_query)
            .trim();
        if host_port.is_empty() {
            None
        } else {
            Some(host_port.to_owned())
        }
    }
}

/// Top-level versioned envelope stored in `<archive_root>/.xarchive-migration/xarchive-state.v1.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationSnapshotEnvelope {
    pub schema_version: u32,
    pub app_version: String,
    pub exported_at: String,
    pub snapshot_id: String,
    pub content_sha256: String,
    pub payload: MigrationPayload,
}

/// Complete, strictly non-sensitive portable state of an XArchive instance.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MigrationPayload {
    pub settings: MigrationSettings,
    pub users: Vec<MigrationUserRecord>,
    pub tweets: Vec<MigrationTweetRecord>,
    pub tags: Vec<MigrationTagRecord>,
    pub auto_tag_rules: Vec<MigrationAutoTagRuleRecord>,
    pub known_accounts: Vec<MigrationKnownAccountRecord>,
    pub telegram_deliveries: Vec<MigrationTelegramDeliveryRecord>,
}

/// All non-sensitive application configuration preserved across upgrades.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MigrationSettings {
    pub use_aria2: bool,
    pub logging_level: Option<String>,
    pub logging_max_files: usize,
    pub theme: Option<String>,
    pub proxy: MigrationProxySettings,
    pub network_timeouts: MigrationNetworkTimeouts,
    pub auto_retry: Option<serde_json::Value>,
    pub notification: Option<serde_json::Value>,
    pub telegram: MigrationTelegramSettings,
    pub extra_settings: Vec<MigrationSettingEntry>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MigrationProxySettings {
    pub proxy_mode: String,
    /// Sanitized host/port URL only; never contains `user:pass@` credentials.
    pub proxy: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MigrationNetworkTimeouts {
    pub extraction_timeout_seconds: u64,
    pub discovery_timeout_seconds: u64,
    pub aria2_connect_timeout_seconds: u64,
    pub aria2_idle_timeout_seconds: u64,
    pub aria2_max_tries: u32,
    pub transfer_timeout_seconds: u64,
    pub telegram_timeout_seconds: u64,
}

/// Non-sensitive Telegram configuration. Deliberately omits bot tokens and
/// secret references (which stay in the OS Credential Manager).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MigrationTelegramSettings {
    pub enabled: bool,
    pub endpoint_mode: String,
    pub api_base: String,
    pub chat_id: String,
    pub message_thread_id: Option<i64>,
    pub auto_send_on_archive: bool,
    pub delete_local_files_after_confirmed: bool,
    pub credential_rotation_resume_policy: String,
    pub upload_mode: String,
    pub connect_timeout_seconds: u64,
    pub upload_processing_timeout_seconds: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationSettingEntry {
    pub key: String,
    pub value_json: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationUserRecord {
    pub x_user_id: String,
    pub stable_directory_name: String,
    pub first_seen_at: String,
    pub last_seen_at: String,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    pub names: Vec<MigrationUserNameRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationUserNameRecord {
    pub username: String,
    pub display_name: Option<String>,
    pub source: String,
    pub observed_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationTweetRecord {
    pub tweet_id: String,
    pub x_user_id: Option<String>,
    pub canonical_url: String,
    pub tweet_type: String,
    pub text: String,
    pub x_created_at: Option<String>,
    pub merged_metadata_json: Option<String>,
    pub archive_directory: Option<String>,
    pub archived_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub reply_to_tweet_id: Option<String>,
    pub quoted_tweet_id: Option<String>,
    pub local_media_purged_at: Option<String>,
    #[serde(default)]
    pub media: Vec<MigrationMediaRecord>,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationMediaRecord {
    pub media_index: i64,
    pub x_media_id: Option<String>,
    pub media_type: String,
    pub relative_path: Option<String>,
    pub mime_type: Option<String>,
    pub size_bytes: Option<i64>,
    pub sha256: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationTagRecord {
    pub name: String,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationAutoTagRuleRecord {
    pub kind: String,
    pub pattern: String,
    pub tag: String,
    pub enabled: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationKnownAccountRecord {
    pub username: String,
    pub profile_url: String,
    pub last_archived_at: Option<String>,
}

/// Confirmed Telegram delivery facts (`state = 'SENT'`) so a migrated instance
/// never re-sends or misclassifies already-delivered tweets as unsent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationTelegramDeliveryRecord {
    pub tweet_id: String,
    pub bot_identity: String,
    pub chat_id: String,
    pub message_thread_id: Option<i64>,
    pub idempotency_key: String,
    pub request_fingerprint: String,
    pub message_kind: String,
    pub telegram_message_id: Option<String>,
    pub results_json: Option<String>,
    pub sent_at: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_proxy_strips_credentials_and_query_secrets() {
        assert_eq!(
            sanitize_proxy_for_migration(Some("http://alice:s3cr3t@127.0.0.1:7890/?key=xyz")),
            Some("http://127.0.0.1:7890/".to_owned())
        );
        assert_eq!(
            sanitize_proxy_for_migration(Some("socks5://user:pass@proxy.local:1080")),
            Some("socks5://proxy.local:1080".to_owned())
        );
        assert_eq!(
            sanitize_proxy_for_migration(Some("http://127.0.0.1:7890")),
            Some("http://127.0.0.1:7890".to_owned())
        );
        assert_eq!(sanitize_proxy_for_migration(Some("   ")), None);
        assert_eq!(sanitize_proxy_for_migration(None), None);
    }

    #[test]
    fn migration_setting_allowlist_excludes_sensitive_keys() {
        assert!(is_allowed_migration_setting_key("download.output_settings"));
        assert!(is_allowed_migration_setting_key(
            "download.metadata_output.v4"
        ));
        assert!(is_allowed_migration_setting_key(
            "download.downloader_arguments"
        ));
        assert!(is_allowed_migration_setting_key(
            "download.migration.auto_sync"
        ));
        assert!(is_allowed_migration_setting_key("ui.theme"));
        assert!(!is_allowed_migration_setting_key("telegram.bot_token"));
        assert!(!is_allowed_migration_setting_key(
            "download.cookies_file_path"
        ));
        assert!(!is_allowed_migration_setting_key("cookies.txt"));
        assert!(!is_allowed_migration_setting_key("aria2.rpc_secret"));
        assert!(!is_allowed_migration_setting_key(
            "ui.pending_account_batch"
        ));
    }
}
