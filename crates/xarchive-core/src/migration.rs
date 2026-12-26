//! Self-contained archive-root migration snapshot contract.
//!
//! Pure data structures and sanitization helpers shared between storage and
//! desktop layers. No filesystem I/O, no SQLite, and **strictly no plaintext
//! credentials** (Bot Token, Cookies, proxy auth, aria2 RPC secret) may ever
//! appear in [`MigrationPayload`].

use serde::{Deserialize, Serialize};

/// Hidden subdirectory inside `<archive_root>` holding the migration snapshot.
pub const ARCHIVE_MIGRATION_DIR: &str = ".xarchive-migration";
/// Snapshot payload filename inside [`ARCHIVE_MIGRATION_DIR`].
pub const ARCHIVE_MIGRATION_FILE: &str = "xarchive-state.v1.json";
/// Standalone manifest filename inside [`ARCHIVE_MIGRATION_DIR`].
pub const ARCHIVE_MIGRATION_MANIFEST_FILE: &str = "manifest.json";
/// Legacy v0.4.x schema version.
pub const ARCHIVE_MIGRATION_SCHEMA_VERSION_V1: u32 = 1;
/// Current schema version for [`MigrationSnapshotEnvelope`] (v0.5.0).
pub const ARCHIVE_MIGRATION_SCHEMA_VERSION: u32 = 2;
/// Minimum compatible application version for `schema_version: 2` snapshots.
pub const ARCHIVE_MIGRATION_MIN_COMPATIBLE_APP: &str = "0.5.0";

/// Tables included in a `schema_version: 2` migration snapshot.
pub const MIGRATION_V2_INCLUDED_TABLES: &[&str] = &[
    "users",
    "user_names",
    "tweets",
    "media",
    "tags",
    "tweet_tags",
    "auto_tag_rules",
    "telegram_outbox",
    "settings_meta",
    "media_assets",
    "tg_deliveries",
    "reconcile_runs",
    "watch_targets",
];

/// Sensitive credential fields and file patterns explicitly excluded from every
/// portable migration snapshot.
pub const MIGRATION_EXCLUDED_SECRETS: &[&str] = &[
    "bot_token",
    "api_hash",
    "mtproto_session",
    "*.session",
    "cookies",
    "proxy_auth",
    "aria2_rpc_secret",
];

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
    !is_forbidden_migration_secret(key) && ALLOWED_MIGRATION_SETTING_KEYS.contains(&key)
}

/// Returns `true` if a key or filename matches any sensitive secret pattern
/// (`bot_token`, `api_hash`, `mtproto_session`, `*.session`, cookies, etc.)
/// that must never be persisted into a migration snapshot.
pub fn is_forbidden_migration_secret(key_or_name: &str) -> bool {
    let lower = key_or_name.trim().to_ascii_lowercase();
    lower.ends_with(".session")
        || lower.contains("bot_token")
        || lower.contains("api_hash")
        || lower.contains("mtproto_session")
        || lower.contains("rpc_secret")
        || lower.contains("cookies")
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

fn default_legacy_schema_version() -> u32 {
    ARCHIVE_MIGRATION_SCHEMA_VERSION_V1
}

/// Standalone manifest written to `<archive_root>/.xarchive-migration/manifest.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationManifest {
    #[serde(default = "default_legacy_schema_version")]
    pub schema_version: u32,
    #[serde(default)]
    pub min_compatible_app: String,
    pub app_version: String,
    pub exported_at: String,
    #[serde(default)]
    pub root_path_normalized: bool,
    #[serde(default)]
    pub included_tables: Vec<String>,
    #[serde(default)]
    pub excluded_secrets: Vec<String>,
    pub snapshot_id: String,
    pub content_sha256: String,
}

/// Top-level versioned envelope stored in `<archive_root>/.xarchive-migration/xarchive-state.v1.json`.
///
/// Legacy v0.4.x snapshots may omit `schema_version` (defaults to `1`) and the
/// v0.5.0 manifest metadata fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationSnapshotEnvelope {
    #[serde(default = "default_legacy_schema_version")]
    pub schema_version: u32,
    #[serde(default)]
    pub min_compatible_app: String,
    pub app_version: String,
    pub exported_at: String,
    #[serde(default)]
    pub root_path_normalized: bool,
    #[serde(default)]
    pub included_tables: Vec<String>,
    #[serde(default)]
    pub excluded_secrets: Vec<String>,
    pub snapshot_id: String,
    pub content_sha256: String,
    pub payload: MigrationPayload,
}

impl MigrationSnapshotEnvelope {
    pub fn to_manifest(&self) -> MigrationManifest {
        MigrationManifest {
            schema_version: self.schema_version,
            min_compatible_app: self.min_compatible_app.clone(),
            app_version: self.app_version.clone(),
            exported_at: self.exported_at.clone(),
            root_path_normalized: self.root_path_normalized,
            included_tables: self.included_tables.clone(),
            excluded_secrets: self.excluded_secrets.clone(),
            snapshot_id: self.snapshot_id.clone(),
            content_sha256: self.content_sha256.clone(),
        }
    }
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
    /// v0.5.0 local media assets ledger (`media_assets`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub media_assets: Vec<MigrationMediaAssetRecord>,
    /// v0.5.0 Telegram delivery ledger (`tg_deliveries`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tg_deliveries: Vec<MigrationTgDeliveryRecord>,
    /// v0.5.0 reconciliation run history (`reconcile_runs`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reconcile_runs: Vec<MigrationReconcileRunRecord>,
    /// v0.6.1+ scheduled watch targets (`watch_targets`, strictly excluding
    /// runtime failure state, browser/profile bindings, run logs, and secrets).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub watch_targets: Vec<MigrationWatchTargetRecord>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub watch: Option<serde_json::Value>,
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
    #[serde(default)]
    pub target_chat_id: Option<String>,
    #[serde(default)]
    pub message_thread_id: Option<i64>,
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

/// Portable `media_assets` record (`schema_version >= 2`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationMediaAssetRecord {
    pub tweet_id: String,
    pub media_index: i64,
    pub media_type: String,
    pub source_url: Option<String>,
    pub local_rel_path: Option<String>,
    pub file_size: Option<i64>,
    pub sha256: Option<String>,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub duration_ms: Option<i64>,
    pub local_state: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Portable `tg_deliveries` record (`schema_version >= 2`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationTgDeliveryRecord {
    pub tweet_id: String,
    /// `media_assets.media_index` (resolved to local `media_asset_id` on import).
    pub media_index: Option<i64>,
    pub chat_id: String,
    pub message_id: i64,
    pub media_group_id: Option<String>,
    pub group_chunk_index: i64,
    pub is_caption_carrier: bool,
    pub upload_mode: String,
    pub file_unique_id: Option<String>,
    pub caption_template_ver: Option<String>,
    pub delivery_state: String,
    pub source: String,
    pub sent_at: String,
    pub last_verified_at: Option<String>,
}

/// Portable `reconcile_runs` record (`schema_version >= 2`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationReconcileRunRecord {
    pub chat_id: String,
    pub provider_type: String,
    pub source_label: Option<String>,
    pub missing_count: i64,
    pub partial_count: i64,
    pub duplicate_count: i64,
    pub orphan_count: i64,
    pub created_at: String,
}

fn default_watch_source_type() -> String {
    "account".to_owned()
}

/// Portable `watch_targets` record (`schema_version >= 2`).
///
/// Deliberately omits machine-local runtime fields (`browser`, `profile`,
/// `next_run_at`, `consecutive_failures`, `paused_reason`, `last_error_*`),
/// run history (`watch_runs`), and all credentials.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationWatchTargetRecord {
    #[serde(default = "default_watch_source_type")]
    pub source_type: String,
    #[serde(default)]
    pub source_key: String,
    pub username: String,
    pub profile_url: String,
    pub enabled: bool,
    pub interval_minutes: u32,
    pub include_reposts: bool,
    pub include_without_media: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_kind: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_seen_tweet_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_checked_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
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
