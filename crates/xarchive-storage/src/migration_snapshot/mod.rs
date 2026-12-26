//! Atomic archive-root migration snapshot I/O, manifest writing, and
//! version-routed SQLite export / idempotent merge import.
//!
//! Snapshots live at `<archive_root>/.xarchive-migration/`:
//! - `xarchive-state.v1.json`: full versioned [`MigrationSnapshotEnvelope`]
//! - `manifest.json`: standalone v2 [`MigrationManifest`] metadata
//!
//! All path checks reject parent traversal and symlinks / Windows reparse
//! points, and writes use a sibling temporary file + `sync_all` + atomic rename.

mod export;
pub mod snapshot_adapter;

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use xarchive_core::{
    ARCHIVE_MIGRATION_DIR, ARCHIVE_MIGRATION_FILE, ARCHIVE_MIGRATION_MANIFEST_FILE,
    ARCHIVE_MIGRATION_MIN_COMPATIBLE_APP, ARCHIVE_MIGRATION_SCHEMA_VERSION,
    ARCHIVE_MIGRATION_SCHEMA_VERSION_V1, MIGRATION_EXCLUDED_SECRETS, MIGRATION_V2_INCLUDED_TABLES,
    MigrationPayload, MigrationSnapshotEnvelope,
};

use crate::file_store::is_reparse_point;
use crate::{Database, StorageError};

pub use snapshot_adapter::V04ToV05SnapshotAdapter;

pub const SETTING_MIGRATION_LAST_IMPORTED_ID: &str = "download.migration.last_imported_snapshot_id";
pub const SETTING_MIGRATION_IGNORED_ID: &str = "download.migration.ignored_snapshot_id";
pub const SETTING_MIGRATION_AUTO_SYNC: &str = "download.migration.auto_sync";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
pub struct MigrationSnapshotSummary {
    pub path: String,
    pub schema_version: u32,
    pub app_version: String,
    pub exported_at: String,
    pub snapshot_id: String,
    pub content_sha256: String,
    #[ts(type = "number")]
    pub size_bytes: u64,
    #[ts(type = "number")]
    pub tweet_count: usize,
    #[ts(type = "number")]
    pub tag_count: usize,
    #[ts(type = "number")]
    pub auto_tag_rule_count: usize,
    #[ts(type = "number")]
    pub telegram_delivery_count: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
pub struct MigrationImportReport {
    pub snapshot_id: String,
    pub already_imported: bool,
    #[ts(type = "number")]
    pub tweets_imported: usize,
    #[ts(type = "number")]
    pub tweets_skipped: usize,
    #[ts(type = "number")]
    pub tags_imported: usize,
    #[ts(type = "number")]
    pub rules_imported: usize,
    #[ts(type = "number")]
    pub telegram_deliveries_imported: usize,
    #[ts(type = "number")]
    pub media_assets_imported: usize,
    #[ts(type = "number")]
    pub tg_deliveries_imported: usize,
    #[ts(type = "number")]
    pub legacy_tg_flagged: usize,
    #[ts(type = "number")]
    pub watch_targets_imported: usize,
    pub settings_applied: bool,
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        hex.push_str(&format!("{byte:02x}"));
    }
    hex
}

pub fn compute_migration_payload_sha256(
    payload: &MigrationPayload,
) -> Result<String, StorageError> {
    let canonical = serde_json::to_vec(payload)?;
    Ok(sha256_hex(&canonical))
}

/// Build a `schema_version: 2` [`MigrationSnapshotEnvelope`] with full v0.5.0
/// manifest metadata (`min_compatible_app`, `root_path_normalized`,
/// `included_tables`, `excluded_secrets`).
pub fn build_migration_snapshot_envelope(
    app_version: &str,
    exported_at: &str,
    payload: MigrationPayload,
) -> Result<MigrationSnapshotEnvelope, StorageError> {
    let content_sha256 = compute_migration_payload_sha256(&payload)?;
    let short_hash = &content_sha256[..12.min(content_sha256.len())];
    let snapshot_id = format!("mig-{short_hash}");
    Ok(MigrationSnapshotEnvelope {
        schema_version: ARCHIVE_MIGRATION_SCHEMA_VERSION,
        min_compatible_app: ARCHIVE_MIGRATION_MIN_COMPATIBLE_APP.to_owned(),
        app_version: app_version.to_owned(),
        exported_at: exported_at.to_owned(),
        root_path_normalized: true,
        included_tables: MIGRATION_V2_INCLUDED_TABLES
            .iter()
            .map(|table| (*table).to_owned())
            .collect(),
        excluded_secrets: MIGRATION_EXCLUDED_SECRETS
            .iter()
            .map(|secret| (*secret).to_owned())
            .collect(),
        snapshot_id,
        content_sha256,
        payload,
    })
}

fn ensure_not_symlink_or_reparse(path: &Path) -> Result<(), StorageError> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() || is_reparse_point(&meta) {
                return Err(StorageError::InvalidPath);
            }
            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(StorageError::Io(error)),
    }
}

fn validate_archive_root_for_migration(archive_root: &Path) -> Result<(), StorageError> {
    if archive_root.as_os_str().is_empty() {
        return Err(StorageError::InvalidPath);
    }
    if archive_root
        .components()
        .any(|component| matches!(component, Component::ParentDir))
    {
        return Err(StorageError::InvalidPath);
    }
    let meta = fs::symlink_metadata(archive_root)?;
    if !meta.file_type().is_dir() || meta.file_type().is_symlink() || is_reparse_point(&meta) {
        return Err(StorageError::InvalidPath);
    }
    Ok(())
}

/// Resolve `<archive_root>/.xarchive-migration/xarchive-state.v1.json` after
/// verifying that neither `archive_root`, the migration directory, nor the
/// snapshot file is a symlink or Windows reparse point.
pub fn migration_snapshot_path(archive_root: &Path) -> Result<PathBuf, StorageError> {
    validate_archive_root_for_migration(archive_root)?;
    let dir = archive_root.join(ARCHIVE_MIGRATION_DIR);
    ensure_not_symlink_or_reparse(&dir)?;
    let file = dir.join(ARCHIVE_MIGRATION_FILE);
    ensure_not_symlink_or_reparse(&file)?;
    Ok(file)
}

/// Resolve `<archive_root>/.xarchive-migration/manifest.json`.
pub fn migration_manifest_path(archive_root: &Path) -> Result<PathBuf, StorageError> {
    validate_archive_root_for_migration(archive_root)?;
    let dir = archive_root.join(ARCHIVE_MIGRATION_DIR);
    ensure_not_symlink_or_reparse(&dir)?;
    let file = dir.join(ARCHIVE_MIGRATION_MANIFEST_FILE);
    ensure_not_symlink_or_reparse(&file)?;
    Ok(file)
}

fn write_file_atomic(
    dir: &Path,
    target: &Path,
    tmp_name: &str,
    bytes: &[u8],
) -> Result<(), StorageError> {
    let tmp_path = dir.join(tmp_name);
    ensure_not_symlink_or_reparse(&tmp_path)?;
    {
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&tmp_path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    ensure_not_symlink_or_reparse(target)?;
    fs::rename(&tmp_path, target)?;
    Ok(())
}

/// Atomically persist a migration snapshot (`xarchive-state.v1.json`) and its
/// `manifest.json` under `<archive_root>/.xarchive-migration/`.
pub fn write_migration_snapshot_atomic(
    archive_root: &Path,
    envelope: &MigrationSnapshotEnvelope,
) -> Result<MigrationSnapshotSummary, StorageError> {
    let target = migration_snapshot_path(archive_root)?;
    let manifest_target = migration_manifest_path(archive_root)?;
    let dir = target.parent().ok_or(StorageError::InvalidPath)?;
    if !dir.exists() {
        fs::create_dir_all(dir)?;
    }
    ensure_not_symlink_or_reparse(dir)?;
    let dir_meta = fs::symlink_metadata(dir)?;
    if !dir_meta.file_type().is_dir() {
        return Err(StorageError::InvalidPath);
    }

    let bytes = serde_json::to_vec_pretty(envelope)?;
    let pid = std::process::id();
    write_file_atomic(
        dir,
        &target,
        &format!(".{ARCHIVE_MIGRATION_FILE}.tmp.{pid}"),
        &bytes,
    )?;

    let manifest = envelope.to_manifest();
    let manifest_bytes = serde_json::to_vec_pretty(&manifest)?;
    write_file_atomic(
        dir,
        &manifest_target,
        &format!(".{ARCHIVE_MIGRATION_MANIFEST_FILE}.tmp.{pid}"),
        &manifest_bytes,
    )?;

    Ok(MigrationSnapshotSummary {
        path: target.display().to_string(),
        schema_version: envelope.schema_version,
        app_version: envelope.app_version.clone(),
        exported_at: envelope.exported_at.clone(),
        snapshot_id: envelope.snapshot_id.clone(),
        content_sha256: envelope.content_sha256.clone(),
        size_bytes: bytes.len() as u64,
        tweet_count: envelope.payload.tweets.len(),
        tag_count: envelope.payload.tags.len(),
        auto_tag_rule_count: envelope.payload.auto_tag_rules.len(),
        telegram_delivery_count: envelope
            .payload
            .tg_deliveries
            .len()
            .max(envelope.payload.telegram_deliveries.len()),
    })
}

/// Read and verify `<archive_root>/.xarchive-migration/xarchive-state.v1.json`.
///
/// Supports:
/// - legacy v0.4.x snapshots (missing `schema_version` or `schema_version == 1`);
/// - v0.5.0 snapshots (`schema_version == 2`).
///
/// Rejects symlinks, future unknown `schema_version > 2`, and SHA-256
/// integrity mismatches.
pub fn read_and_verify_migration_snapshot(
    archive_root: &Path,
) -> Result<Option<(MigrationSnapshotEnvelope, u64)>, StorageError> {
    let target = migration_snapshot_path(archive_root)?;
    if !target.exists() {
        return Ok(None);
    }
    let meta = fs::symlink_metadata(&target)?;
    if !meta.file_type().is_file() || meta.file_type().is_symlink() || is_reparse_point(&meta) {
        return Err(StorageError::InvalidPath);
    }
    let bytes = fs::read(&target)?;
    let size_bytes = bytes.len() as u64;

    // Inspect raw JSON first to detect unknown future `schema_version > 2`
    // before strict struct deserialization, giving a clear version error.
    let raw_value: serde_json::Value = serde_json::from_slice(&bytes)?;
    let detected_version = raw_value
        .get("schema_version")
        .and_then(serde_json::Value::as_u64)
        .map(|v| v as u32)
        .unwrap_or(ARCHIVE_MIGRATION_SCHEMA_VERSION_V1);

    if detected_version > ARCHIVE_MIGRATION_SCHEMA_VERSION {
        return Err(StorageError::InvalidMetadata(format!(
            "当前应用版本过旧，无法导入 schema_version={} 的迁移快照（最高支持 schema_version={}），请升级 Tw2TG 后重试",
            detected_version, ARCHIVE_MIGRATION_SCHEMA_VERSION
        )));
    }
    if detected_version == 0 {
        return Err(StorageError::InvalidMetadata(
            "unsupported migration snapshot schema_version: 0".to_owned(),
        ));
    }

    let envelope: MigrationSnapshotEnvelope = serde_json::from_value(raw_value)?;
    let expected_hash = compute_migration_payload_sha256(&envelope.payload)?;
    if expected_hash != envelope.content_sha256 {
        return Err(StorageError::InvalidMetadata(
            "migration snapshot content_sha256 mismatch".to_owned(),
        ));
    }
    Ok(Some((envelope, size_bytes)))
}

impl Database {
    /// True when the local database has no archived tweets, tags, or auto-tag rules.
    pub fn is_migration_target_empty(&self) -> Result<bool, StorageError> {
        let archived_tweets: i64 = self.connection.query_row(
            "SELECT COUNT(*) FROM tweets WHERE archived_at IS NOT NULL",
            [],
            |row| row.get(0),
        )?;
        let tags: i64 = self
            .connection
            .query_row("SELECT COUNT(*) FROM tags", [], |row| row.get(0))?;
        let rules: i64 =
            self.connection
                .query_row("SELECT COUNT(*) FROM auto_tag_rules", [], |row| row.get(0))?;
        Ok(archived_tweets == 0 && tags == 0 && rules == 0)
    }

    pub fn last_imported_migration_snapshot_id(&self) -> Result<Option<String>, StorageError> {
        Ok(self
            .get_setting(SETTING_MIGRATION_LAST_IMPORTED_ID)?
            .map(|raw| serde_json::from_str::<String>(&raw).unwrap_or(raw)))
    }

    pub fn ignored_migration_snapshot_id(&self) -> Result<Option<String>, StorageError> {
        Ok(self
            .get_setting(SETTING_MIGRATION_IGNORED_ID)?
            .map(|raw| serde_json::from_str::<String>(&raw).unwrap_or(raw)))
    }

    pub fn set_ignored_migration_snapshot_id(
        &self,
        snapshot_id: &str,
        now: &str,
    ) -> Result<(), StorageError> {
        let encoded = serde_json::to_string(snapshot_id)?;
        self.set_setting(SETTING_MIGRATION_IGNORED_ID, &encoded, now)
    }

    pub fn migration_auto_sync_enabled(&self) -> Result<bool, StorageError> {
        match self.get_setting(SETTING_MIGRATION_AUTO_SYNC)? {
            Some(raw) => Ok(raw.trim() != "false"),
            None => Ok(true),
        }
    }

    pub fn set_migration_auto_sync_enabled(
        &self,
        enabled: bool,
        now: &str,
    ) -> Result<(), StorageError> {
        self.set_setting(
            SETTING_MIGRATION_AUTO_SYNC,
            if enabled { "true" } else { "false" },
            now,
        )
    }
}
