//! Atomic archive-root migration snapshot I/O and transactional SQLite
//! export / idempotent merge import.
//!
//! Snapshots live at `<archive_root>/.xarchive-migration/xarchive-state.v1.json`.
//! All path checks reject parent traversal and symlinks / Windows reparse points,
//! and writes use a sibling temporary file + `sync_all` + atomic rename.

use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Component, Path, PathBuf};

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use xarchive_core::{
    ARCHIVE_MIGRATION_DIR, ARCHIVE_MIGRATION_FILE, ARCHIVE_MIGRATION_SCHEMA_VERSION,
    MigrationAutoTagRuleRecord, MigrationKnownAccountRecord, MigrationMediaRecord,
    MigrationPayload, MigrationSettingEntry, MigrationSettings, MigrationSnapshotEnvelope,
    MigrationTagRecord, MigrationTelegramDeliveryRecord, MigrationTweetRecord,
    MigrationUserNameRecord, MigrationUserRecord, is_allowed_migration_setting_key,
};

use crate::file_store::is_reparse_point;
use crate::{Database, StorageError};

pub const SETTING_MIGRATION_LAST_IMPORTED_ID: &str = "download.migration.last_imported_snapshot_id";
pub const SETTING_MIGRATION_IGNORED_ID: &str = "download.migration.ignored_snapshot_id";
pub const SETTING_MIGRATION_AUTO_SYNC: &str = "download.migration.auto_sync";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationSnapshotSummary {
    pub path: String,
    pub schema_version: u32,
    pub app_version: String,
    pub exported_at: String,
    pub snapshot_id: String,
    pub content_sha256: String,
    pub size_bytes: u64,
    pub tweet_count: usize,
    pub tag_count: usize,
    pub auto_tag_rule_count: usize,
    pub telegram_delivery_count: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationImportReport {
    pub snapshot_id: String,
    pub already_imported: bool,
    pub tweets_imported: usize,
    pub tweets_skipped: usize,
    pub tags_imported: usize,
    pub rules_imported: usize,
    pub telegram_deliveries_imported: usize,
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
        app_version: app_version.to_owned(),
        exported_at: exported_at.to_owned(),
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

/// Atomically persist a migration snapshot under `<archive_root>/.xarchive-migration/`.
pub fn write_migration_snapshot_atomic(
    archive_root: &Path,
    envelope: &MigrationSnapshotEnvelope,
) -> Result<MigrationSnapshotSummary, StorageError> {
    let target = migration_snapshot_path(archive_root)?;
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
    let tmp_name = format!(".{ARCHIVE_MIGRATION_FILE}.tmp.{}", std::process::id());
    let tmp_path = dir.join(tmp_name);
    ensure_not_symlink_or_reparse(&tmp_path)?;

    {
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&tmp_path)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
    }

    ensure_not_symlink_or_reparse(&target)?;
    fs::rename(&tmp_path, &target)?;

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
        telegram_delivery_count: envelope.payload.telegram_deliveries.len(),
    })
}

/// Read and verify `<archive_root>/.xarchive-migration/xarchive-state.v1.json`.
///
/// Returns `Ok(None)` when no snapshot exists yet. Rejects symlinks, unsupported
/// schema versions, and SHA-256 integrity mismatches.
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
    let envelope: MigrationSnapshotEnvelope = serde_json::from_slice(&bytes)?;
    if envelope.schema_version != ARCHIVE_MIGRATION_SCHEMA_VERSION {
        return Err(StorageError::InvalidMetadata(format!(
            "unsupported migration snapshot schema_version: {}",
            envelope.schema_version
        )));
    }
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

    /// Export all core business tables and allowlisted non-sensitive settings
    /// into a portable [`MigrationPayload`].
    pub fn export_migration_payload(
        &self,
        mut settings: MigrationSettings,
    ) -> Result<MigrationPayload, StorageError> {
        // Only export explicitly allowlisted non-sensitive settings_meta keys.
        let mut extra_settings = Vec::new();
        {
            let mut stmt = self.connection.prepare(
                "SELECT key, value_json, updated_at FROM settings_meta ORDER BY key ASC",
            )?;
            let rows = stmt.query_map([], |row| {
                Ok(MigrationSettingEntry {
                    key: row.get(0)?,
                    value_json: row.get(1)?,
                    updated_at: row.get(2)?,
                })
            })?;
            for entry in rows {
                let entry = entry?;
                if is_allowed_migration_setting_key(&entry.key) {
                    extra_settings.push(entry);
                }
            }
        }
        settings.extra_settings = extra_settings;

        // Export users + user_names.
        let mut user_id_to_x_id: HashMap<i64, String> = HashMap::new();
        let mut users = Vec::new();
        {
            let mut user_stmt = self.connection.prepare(
                "SELECT id, x_user_id, stable_directory_name, first_seen_at, last_seen_at, created_at, updated_at
                 FROM users ORDER BY x_user_id ASC",
            )?;
            let mut name_stmt = self.connection.prepare(
                "SELECT username, display_name, source, observed_at
                 FROM user_names WHERE user_id = ?1 ORDER BY id ASC",
            )?;
            let user_rows = user_stmt.query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?,
                ))
            })?;
            for row in user_rows {
                let (
                    id,
                    x_user_id,
                    stable_directory_name,
                    first_seen_at,
                    last_seen_at,
                    created_at,
                    updated_at,
                ) = row?;
                user_id_to_x_id.insert(id, x_user_id.clone());
                let names = name_stmt
                    .query_map([id], |n| {
                        Ok(MigrationUserNameRecord {
                            username: n.get(0)?,
                            display_name: n.get(1)?,
                            source: n.get(2)?,
                            observed_at: n.get(3)?,
                        })
                    })?
                    .collect::<Result<Vec<_>, _>>()?;
                users.push(MigrationUserRecord {
                    x_user_id,
                    stable_directory_name,
                    first_seen_at,
                    last_seen_at,
                    created_at,
                    updated_at,
                    names,
                });
            }
        }

        // Export archived tweets + their media and tag names.
        let mut tweets = Vec::new();
        {
            let mut tweet_stmt = self.connection.prepare(
                "SELECT id, tweet_id, user_id, canonical_url, tweet_type, text, x_created_at,
                        merged_metadata_json, archive_directory, archived_at, created_at, updated_at,
                        reply_to_tweet_id, quoted_tweet_id, local_media_purged_at
                 FROM tweets
                 WHERE archived_at IS NOT NULL
                 ORDER BY tweet_id ASC",
            )?;
            let mut media_stmt = self.connection.prepare(
                "SELECT media_index, x_media_id, media_type, relative_path, mime_type,
                        size_bytes, sha256, created_at, updated_at
                 FROM media WHERE tweet_id = ?1 ORDER BY media_index ASC",
            )?;
            let mut tag_stmt = self.connection.prepare(
                "SELECT tg.name FROM tweet_tags tt
                 JOIN tags tg ON tg.id = tt.tag_id
                 WHERE tt.tweet_id = ?1 ORDER BY tg.name ASC",
            )?;
            let rows = tweet_stmt.query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<i64>>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, Option<String>>(6)?,
                    row.get::<_, Option<String>>(7)?,
                    row.get::<_, Option<String>>(8)?,
                    row.get::<_, Option<String>>(9)?,
                    row.get::<_, String>(10)?,
                    row.get::<_, String>(11)?,
                    row.get::<_, Option<String>>(12)?,
                    row.get::<_, Option<String>>(13)?,
                    row.get::<_, Option<String>>(14)?,
                ))
            })?;
            for row in rows {
                let (
                    row_id,
                    tweet_id,
                    user_id,
                    canonical_url,
                    tweet_type,
                    text,
                    x_created_at,
                    merged_metadata_json,
                    archive_directory,
                    archived_at,
                    created_at,
                    updated_at,
                    reply_to_tweet_id,
                    quoted_tweet_id,
                    local_media_purged_at,
                ) = row?;
                let media = media_stmt
                    .query_map([row_id], |m| {
                        Ok(MigrationMediaRecord {
                            media_index: m.get(0)?,
                            x_media_id: m.get(1)?,
                            media_type: m.get(2)?,
                            relative_path: m.get(3)?,
                            mime_type: m.get(4)?,
                            size_bytes: m.get(5)?,
                            sha256: m.get(6)?,
                            created_at: m.get(7)?,
                            updated_at: m.get(8)?,
                        })
                    })?
                    .collect::<Result<Vec<_>, _>>()?;
                let tweet_tags = tag_stmt
                    .query_map([row_id], |t| t.get::<_, String>(0))?
                    .collect::<Result<Vec<_>, _>>()?;
                tweets.push(MigrationTweetRecord {
                    tweet_id,
                    x_user_id: user_id.and_then(|uid| user_id_to_x_id.get(&uid).cloned()),
                    canonical_url,
                    tweet_type,
                    text,
                    x_created_at,
                    merged_metadata_json,
                    archive_directory,
                    archived_at,
                    created_at,
                    updated_at,
                    reply_to_tweet_id,
                    quoted_tweet_id,
                    local_media_purged_at,
                    media,
                    tags: tweet_tags,
                });
            }
        }

        // Export tags.
        let tags = {
            let mut stmt = self
                .connection
                .prepare("SELECT name, created_at FROM tags ORDER BY name ASC")?;
            stmt.query_map([], |row| {
                Ok(MigrationTagRecord {
                    name: row.get(0)?,
                    created_at: row.get(1)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?
        };

        // Export auto-tag rules.
        let auto_tag_rules = {
            let mut stmt = self.connection.prepare(
                "SELECT kind, pattern, tag, enabled, created_at
                 FROM auto_tag_rules ORDER BY id ASC",
            )?;
            stmt.query_map([], |row| {
                Ok(MigrationAutoTagRuleRecord {
                    kind: row.get(0)?,
                    pattern: row.get(1)?,
                    tag: row.get(2)?,
                    enabled: row.get::<_, i64>(3)? != 0,
                    created_at: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?
        };

        // Export known accounts & incremental watermarks.
        let known_accounts = self
            .list_known_batch_accounts(500)?
            .into_iter()
            .map(|account| MigrationKnownAccountRecord {
                username: account.username,
                profile_url: account.profile_url,
                last_archived_at: account.last_archived_at,
            })
            .collect();

        // Export confirmed Telegram deliveries (`state = 'SENT'`).
        let telegram_deliveries = {
            let mut stmt = self.connection.prepare(
                "SELECT t.tweet_id, o.bot_identity, o.chat_id, o.message_thread_id,
                        o.idempotency_key, o.request_fingerprint, o.message_kind,
                        o.telegram_message_id, o.results_json, o.updated_at
                 FROM telegram_outbox o
                 JOIN tweets t ON t.id = o.tweet_id
                 WHERE o.state = 'SENT'
                 ORDER BY o.id ASC",
            )?;
            stmt.query_map([], |row| {
                Ok(MigrationTelegramDeliveryRecord {
                    tweet_id: row.get(0)?,
                    bot_identity: row.get(1)?,
                    chat_id: row.get(2)?,
                    message_thread_id: row.get(3)?,
                    idempotency_key: row.get(4)?,
                    request_fingerprint: row.get(5)?,
                    message_kind: row.get(6)?,
                    telegram_message_id: row.get(7)?,
                    results_json: row.get(8)?,
                    sent_at: row.get(9)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?
        };

        Ok(MigrationPayload {
            settings,
            users,
            tweets,
            tags,
            auto_tag_rules,
            known_accounts,
            telegram_deliveries,
        })
    }

    /// Idempotently merge a verified [`MigrationSnapshotEnvelope`] into this
    /// database inside a single SQLite transaction.
    pub fn import_migration_snapshot(
        &self,
        envelope: &MigrationSnapshotEnvelope,
        now: &str,
    ) -> Result<MigrationImportReport, StorageError> {
        if envelope.schema_version != ARCHIVE_MIGRATION_SCHEMA_VERSION {
            return Err(StorageError::InvalidMetadata(format!(
                "unsupported migration snapshot schema_version: {}",
                envelope.schema_version
            )));
        }
        let expected_hash = compute_migration_payload_sha256(&envelope.payload)?;
        if expected_hash != envelope.content_sha256 {
            return Err(StorageError::InvalidMetadata(
                "migration snapshot content_sha256 mismatch".to_owned(),
            ));
        }

        if self.last_imported_migration_snapshot_id()?.as_deref()
            == Some(envelope.snapshot_id.as_str())
        {
            return Ok(MigrationImportReport {
                snapshot_id: envelope.snapshot_id.clone(),
                already_imported: true,
                ..MigrationImportReport::default()
            });
        }

        let tx = self.connection.unchecked_transaction()?;
        let mut report = MigrationImportReport {
            snapshot_id: envelope.snapshot_id.clone(),
            already_imported: false,
            settings_applied: true,
            ..MigrationImportReport::default()
        };

        // 1. Merge users and user_names.
        let mut x_user_to_row: HashMap<String, i64> = HashMap::new();
        for user in &envelope.payload.users {
            tx.execute(
                "INSERT INTO users (x_user_id, stable_directory_name, first_seen_at, last_seen_at, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(x_user_id) DO UPDATE SET
                   last_seen_at = CASE WHEN excluded.last_seen_at > users.last_seen_at THEN excluded.last_seen_at ELSE users.last_seen_at END,
                   updated_at = excluded.updated_at",
                params![
                    user.x_user_id,
                    user.stable_directory_name,
                    user.first_seen_at,
                    user.last_seen_at,
                    user.created_at,
                    user.updated_at,
                ],
            )?;
            let user_row_id: i64 = tx.query_row(
                "SELECT id FROM users WHERE x_user_id = ?1",
                [&user.x_user_id],
                |row| row.get(0),
            )?;
            x_user_to_row.insert(user.x_user_id.clone(), user_row_id);

            for name in &user.names {
                let exists: Option<i64> = tx
                    .query_row(
                        "SELECT id FROM user_names
                         WHERE user_id = ?1 AND username = ?2 AND COALESCE(display_name, '') = COALESCE(?3, '')
                         LIMIT 1",
                        params![user_row_id, name.username, name.display_name],
                        |row| row.get(0),
                    )
                    .optional()?;
                if exists.is_none() {
                    tx.execute(
                        "INSERT INTO user_names (user_id, username, display_name, source, observed_at)
                         VALUES (?1, ?2, ?3, ?4, ?5)",
                        params![
                            user_row_id,
                            name.username,
                            name.display_name,
                            name.source,
                            name.observed_at,
                        ],
                    )?;
                }
            }
        }

        // 2. Merge tags.
        let mut tag_name_to_id: HashMap<String, i64> = HashMap::new();
        for tag in &envelope.payload.tags {
            let inserted = tx.execute(
                "INSERT OR IGNORE INTO tags (name, created_at) VALUES (?1, ?2)",
                params![tag.name, tag.created_at],
            )?;
            if inserted > 0 {
                report.tags_imported += 1;
            }
            let tag_id: i64 =
                tx.query_row("SELECT id FROM tags WHERE name = ?1", [&tag.name], |row| {
                    row.get(0)
                })?;
            tag_name_to_id.insert(tag.name.clone(), tag_id);
        }

        // 3. Merge tweets, media, and tweet_tags.
        let mut tweet_id_to_row: HashMap<String, i64> = HashMap::new();
        for tweet in &envelope.payload.tweets {
            let user_row_id = tweet
                .x_user_id
                .as_deref()
                .and_then(|xid| x_user_to_row.get(xid).copied());
            let existing: Option<(i64, Option<String>)> = tx
                .query_row(
                    "SELECT id, archived_at FROM tweets WHERE tweet_id = ?1",
                    [&tweet.tweet_id],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()?;

            let tweet_row_id = match existing {
                Some((row_id, archived_at)) => {
                    if archived_at.is_none() && tweet.archived_at.is_some() {
                        tx.execute(
                            "UPDATE tweets SET
                                user_id = COALESCE(user_id, ?1),
                                text = CASE WHEN text = '' THEN ?2 ELSE text END,
                                x_created_at = COALESCE(x_created_at, ?3),
                                merged_metadata_json = COALESCE(merged_metadata_json, ?4),
                                archive_directory = COALESCE(archive_directory, ?5),
                                archived_at = COALESCE(archived_at, ?6),
                                reply_to_tweet_id = COALESCE(reply_to_tweet_id, ?7),
                                quoted_tweet_id = COALESCE(quoted_tweet_id, ?8),
                                local_media_purged_at = COALESCE(local_media_purged_at, ?9),
                                updated_at = ?10
                             WHERE id = ?11",
                            params![
                                user_row_id,
                                tweet.text,
                                tweet.x_created_at,
                                tweet.merged_metadata_json,
                                tweet.archive_directory,
                                tweet.archived_at,
                                tweet.reply_to_tweet_id,
                                tweet.quoted_tweet_id,
                                tweet.local_media_purged_at,
                                tweet.updated_at,
                                row_id,
                            ],
                        )?;
                        report.tweets_imported += 1;
                    } else {
                        // Preserve existing archived record; only backfill purge/relationship facts if absent.
                        tx.execute(
                            "UPDATE tweets SET
                                local_media_purged_at = COALESCE(local_media_purged_at, ?1),
                                reply_to_tweet_id = COALESCE(reply_to_tweet_id, ?2),
                                quoted_tweet_id = COALESCE(quoted_tweet_id, ?3)
                             WHERE id = ?4",
                            params![
                                tweet.local_media_purged_at,
                                tweet.reply_to_tweet_id,
                                tweet.quoted_tweet_id,
                                row_id,
                            ],
                        )?;
                        report.tweets_skipped += 1;
                    }
                    row_id
                }
                None => {
                    tx.execute(
                        "INSERT INTO tweets (
                            tweet_id, user_id, canonical_url, tweet_type, text, x_created_at,
                            merged_metadata_json, archive_directory, archived_at, created_at,
                            updated_at, reply_to_tweet_id, quoted_tweet_id, local_media_purged_at
                         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
                        params![
                            tweet.tweet_id,
                            user_row_id,
                            tweet.canonical_url,
                            tweet.tweet_type,
                            tweet.text,
                            tweet.x_created_at,
                            tweet.merged_metadata_json,
                            tweet.archive_directory,
                            tweet.archived_at,
                            tweet.created_at,
                            tweet.updated_at,
                            tweet.reply_to_tweet_id,
                            tweet.quoted_tweet_id,
                            tweet.local_media_purged_at,
                        ],
                    )?;
                    report.tweets_imported += 1;
                    tx.last_insert_rowid()
                }
            };
            tweet_id_to_row.insert(tweet.tweet_id.clone(), tweet_row_id);

            for media in &tweet.media {
                tx.execute(
                    "INSERT OR IGNORE INTO media (
                        tweet_id, media_index, x_media_id, media_type, relative_path,
                        mime_type, size_bytes, sha256, created_at, updated_at
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                    params![
                        tweet_row_id,
                        media.media_index,
                        media.x_media_id,
                        media.media_type,
                        media.relative_path,
                        media.mime_type,
                        media.size_bytes,
                        media.sha256,
                        media.created_at,
                        media.updated_at,
                    ],
                )?;
            }

            for tag_name in &tweet.tags {
                let tag_id = if let Some(&id) = tag_name_to_id.get(tag_name) {
                    id
                } else {
                    let inserted = tx.execute(
                        "INSERT OR IGNORE INTO tags (name, created_at) VALUES (?1, ?2)",
                        params![tag_name, now],
                    )?;
                    if inserted > 0 {
                        report.tags_imported += 1;
                    }
                    let id: i64 =
                        tx.query_row("SELECT id FROM tags WHERE name = ?1", [tag_name], |row| {
                            row.get(0)
                        })?;
                    tag_name_to_id.insert(tag_name.clone(), id);
                    id
                };
                tx.execute(
                    "INSERT OR IGNORE INTO tweet_tags (tweet_id, tag_id) VALUES (?1, ?2)",
                    params![tweet_row_id, tag_id],
                )?;
            }
        }

        // 4. Merge auto-tag rules.
        for rule in &envelope.payload.auto_tag_rules {
            let inserted = tx.execute(
                "INSERT OR IGNORE INTO auto_tag_rules (kind, pattern, tag, enabled, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    rule.kind,
                    rule.pattern,
                    rule.tag,
                    if rule.enabled { 1 } else { 0 },
                    rule.created_at,
                ],
            )?;
            if inserted > 0 {
                report.rules_imported += 1;
            }
        }

        // 5. Merge confirmed Telegram delivery facts (`state = 'SENT'`).
        for delivery in &envelope.payload.telegram_deliveries {
            let tweet_row_id = match tweet_id_to_row.get(&delivery.tweet_id).copied() {
                Some(id) => Some(id),
                None => tx
                    .query_row(
                        "SELECT id FROM tweets WHERE tweet_id = ?1",
                        [&delivery.tweet_id],
                        |row| row.get(0),
                    )
                    .optional()?,
            };
            let Some(tweet_row_id) = tweet_row_id else {
                continue;
            };
            let target_scope = format!(
                "{}:{}",
                delivery.chat_id,
                delivery
                    .message_thread_id
                    .map_or_else(|| "none".to_owned(), |id| id.to_string())
            );
            let inserted = tx.execute(
                "INSERT OR IGNORE INTO telegram_outbox (
                    bot_identity, target_scope, chat_id, message_thread_id, idempotency_key,
                    request_fingerprint, message_kind, config_version, plan_version,
                    plan_order, tweet_id, state, attempt_count, request_started,
                    telegram_message_id, results_json, created_at, updated_at
                 ) VALUES (
                    ?1, ?2, ?3, ?4, ?5, ?6, ?7, 1, 3, 0, ?8, 'SENT', 1, 1, ?9, ?10, ?11, ?11
                 )",
                params![
                    delivery.bot_identity,
                    target_scope,
                    delivery.chat_id,
                    delivery.message_thread_id,
                    delivery.idempotency_key,
                    delivery.request_fingerprint,
                    delivery.message_kind,
                    tweet_row_id,
                    delivery.telegram_message_id,
                    delivery.results_json,
                    delivery.sent_at,
                ],
            )?;
            if inserted > 0 {
                report.telegram_deliveries_imported += 1;
            }
        }

        // 6. Merge allowlisted non-sensitive settings_meta entries.
        for entry in &envelope.payload.settings.extra_settings {
            if is_allowed_migration_setting_key(&entry.key) {
                tx.execute(
                    "INSERT INTO settings_meta (key, value_json, updated_at)
                     VALUES (?1, ?2, ?3)
                     ON CONFLICT(key) DO UPDATE SET
                       value_json = excluded.value_json,
                       updated_at = excluded.updated_at",
                    params![entry.key, entry.value_json, entry.updated_at],
                )?;
            }
        }

        // 7. Record imported snapshot cursor (valid JSON string).
        let encoded_snapshot_id = serde_json::to_string(&envelope.snapshot_id)?;
        tx.execute(
            "INSERT INTO settings_meta (key, value_json, updated_at)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
            params![
                SETTING_MIGRATION_LAST_IMPORTED_ID,
                encoded_snapshot_id,
                now
            ],
        )?;

        tx.commit()?;
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xarchive_core::{
        ArchiveAuthor, ArchiveMedia, ArchiveMetadata, MigrationProxySettings,
        MigrationTelegramSettings, sanitize_proxy_for_migration,
    };

    fn unique_temp_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "xarchive-mig-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn seed_source_db() -> Database {
        let db = Database::open_in_memory().unwrap();
        let user_id = db
            .upsert_user("42", Some("alice"), Some("Alice"), "2026-12-15T10:00:00Z")
            .unwrap();
        let tweet_row = db
            .insert_tweet_for_user(
                "10001",
                "https://x.com/alice/status/10001",
                "post",
                "hello archive",
                Some(user_id),
                "2026-12-15T10:00:00Z",
            )
            .unwrap();
        let meta = ArchiveMetadata {
            schema_version: 1,
            tweet_id: "10001".into(),
            url: "https://x.com/alice/status/10001".into(),
            tweet_type: "post".into(),
            author: ArchiveAuthor {
                user_id: Some("42".into()),
                username: Some("alice".into()),
                display_name: Some("Alice".into()),
            },
            created_at: Some("2026-12-15T09:00:00Z".into()),
            text: "hello archive".into(),
            media: vec![ArchiveMedia {
                index: 1,
                media_id: Some("m1".into()),
                media_type: "photo".into(),
                file: "media/01.jpg".into(),
                mime_type: Some("image/jpeg".into()),
                size_bytes: 123,
                sha256: "a".repeat(64),
            }],
            archived_at: "2026-12-15T10:00:00Z".into(),
            reply_to: None,
            quoted_tweet: None,
        };
        db.update_tweet_metadata(tweet_row, &meta, "Tweets/alice/10001")
            .unwrap();
        db.insert_media(tweet_row, &meta.media[0], "2026-12-15T10:00:00Z")
            .unwrap();
        db.add_tweet_tag_by_id("10001", "illustration", "2026-12-15T10:00:00Z")
            .unwrap();
        db.add_auto_tag_rule("username", "alice", "fav-artist", "2026-12-15T10:00:00Z")
            .unwrap();
        db.set_setting(
            "download.output_settings",
            r#"{"naming_mode":"tweet_id"}"#,
            "2026-12-15T10:00:00Z",
        )
        .unwrap();
        // Deliberately store a sensitive-looking key directly in settings_meta to prove it is NEVER exported.
        db.execute_batch(
            "INSERT INTO settings_meta (key, value_json, updated_at) VALUES
             ('telegram.bot_token', '\"999999:SUPER_SECRET_TOKEN\"', '2026-12-15T10:00:00Z'),
             ('download.cookies_file_path', '\"auth_token=TOP_SECRET_COOKIE\"', '2026-12-15T10:00:00Z');",
        )
        .unwrap();
        // Record a confirmed Telegram delivery (`SENT`).
        db.execute_batch(&format!(
            "INSERT INTO telegram_outbox (
                bot_identity, target_scope, chat_id, idempotency_key, request_fingerprint, message_kind,
                tweet_id, state, attempt_count, request_started, telegram_message_id,
                created_at, updated_at
             ) VALUES (
                'telegram-bot:42', '-10012345:none', '-10012345', 'tweet-10001:media:0', 'fp-1', 'photo',
                {tweet_row}, 'SENT', 1, 1, '777', '2026-12-15T10:01:00Z', '2026-12-15T10:01:00Z'
             );"
        ))
        .unwrap();
        db
    }

    #[test]
    fn roundtrips_snapshot_and_guarantees_zero_secret_leakage() {
        let root = unique_temp_dir("roundtrip");
        let source = seed_source_db();
        let settings = MigrationSettings {
            use_aria2: true,
            logging_level: Some("info".into()),
            logging_max_files: 10,
            theme: Some("dark".into()),
            proxy: MigrationProxySettings {
                proxy_mode: "manual".into(),
                proxy: sanitize_proxy_for_migration(Some(
                    "http://user:TOP_SECRET_PASS@127.0.0.1:7890",
                )),
            },
            telegram: MigrationTelegramSettings {
                enabled: true,
                endpoint_mode: "cloud".into(),
                api_base: "https://api.telegram.org".into(),
                chat_id: "-10012345".into(),
                ..MigrationTelegramSettings::default()
            },
            ..MigrationSettings::default()
        };

        let payload = source.export_migration_payload(settings).unwrap();
        let envelope =
            build_migration_snapshot_envelope("0.4.2", "2026-12-15T12:00:00Z", payload).unwrap();
        let summary = write_migration_snapshot_atomic(&root, &envelope).unwrap();
        assert_eq!(summary.tweet_count, 1);
        assert_eq!(summary.auto_tag_rule_count, 1);
        assert_eq!(summary.telegram_delivery_count, 1);

        let raw = fs::read_to_string(
            root.join(ARCHIVE_MIGRATION_DIR)
                .join(ARCHIVE_MIGRATION_FILE),
        )
        .unwrap();
        assert!(!raw.contains("SUPER_SECRET_TOKEN"));
        assert!(!raw.contains("TOP_SECRET_COOKIE"));
        assert!(!raw.contains("TOP_SECRET_PASS"));
        assert!(raw.contains("http://127.0.0.1:7890"));

        let (loaded, size) = read_and_verify_migration_snapshot(&root)
            .unwrap()
            .expect("snapshot exists");
        assert!(size > 0);
        assert_eq!(loaded, envelope);

        // Import into a brand-new empty DB.
        let target = Database::open_in_memory().unwrap();
        assert!(target.is_migration_target_empty().unwrap());
        let first = target
            .import_migration_snapshot(&loaded, "2026-12-15T12:05:00Z")
            .unwrap();
        assert!(!first.already_imported);
        assert_eq!(first.tweets_imported, 1);
        assert_eq!(first.rules_imported, 1);
        assert_eq!(first.telegram_deliveries_imported, 1);
        assert!(!target.is_migration_target_empty().unwrap());

        let detail = target.get_archived_tweet_detail("10001").unwrap().unwrap();
        assert_eq!(detail.card.username.as_deref(), Some("alice"));
        assert!(detail.card.tags.contains(&"illustration".to_owned()));
        assert_eq!(detail.media.len(), 1);
        let row_id = target.tweet_row_id("10001").unwrap();
        assert!(
            target
                .all_outbox_entries_confirmed_for_tweet("telegram-bot:42", "-10012345", row_id)
                .unwrap()
        );

        // Importing the exact same snapshot_id again is skipped cleanly.
        let second = target
            .import_migration_snapshot(&loaded, "2026-12-15T12:06:00Z")
            .unwrap();
        assert!(second.already_imported);
        assert_eq!(second.tweets_imported, 0);

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn rejects_tampered_sha256_and_merges_idempotently_into_non_empty_db() {
        let root = unique_temp_dir("tamper-and-merge");
        let source = seed_source_db();
        let payload = source
            .export_migration_payload(MigrationSettings::default())
            .unwrap();
        let envelope =
            build_migration_snapshot_envelope("0.4.2", "2026-12-15T12:00:00Z", payload).unwrap();
        write_migration_snapshot_atomic(&root, &envelope).unwrap();

        // Non-empty DB already has tweet 10001 and an extra tweet 20002.
        let target = Database::open_in_memory().unwrap();
        let existing_row = target
            .insert_tweet(
                "10001",
                "https://x.com/alice/status/10001",
                "post",
                "local text",
                "2026-12-15T10:00:00Z",
            )
            .unwrap();
        let existing_meta = ArchiveMetadata {
            schema_version: 1,
            tweet_id: "10001".into(),
            url: "https://x.com/alice/status/10001".into(),
            tweet_type: "post".into(),
            author: ArchiveAuthor {
                user_id: None,
                username: Some("alice".into()),
                display_name: None,
            },
            created_at: None,
            text: "local text".into(),
            media: Vec::new(),
            archived_at: "2026-12-15T10:00:00Z".into(),
            reply_to: None,
            quoted_tweet: None,
        };
        target
            .update_tweet_metadata(existing_row, &existing_meta, "Tweets/alice/10001")
            .unwrap();
        assert!(!target.is_migration_target_empty().unwrap());

        let report = target
            .import_migration_snapshot(&envelope, "2026-12-15T12:10:00Z")
            .unwrap();
        assert_eq!(report.tweets_skipped, 1);
        assert_eq!(report.tweets_imported, 0);
        assert_eq!(report.rules_imported, 1);
        // Existing tweet text is preserved (not overwritten).
        let detail = target.get_archived_tweet_detail("10001").unwrap().unwrap();
        assert_eq!(detail.card.text.as_deref(), Some("local text"));

        // Tamper with snapshot file on disk -> read_and_verify must reject.
        let snap_path = root
            .join(ARCHIVE_MIGRATION_DIR)
            .join(ARCHIVE_MIGRATION_FILE);
        let tampered = fs::read_to_string(&snap_path)
            .unwrap()
            .replace("hello archive", "tampered text");
        fs::write(&snap_path, tampered).unwrap();
        assert!(read_and_verify_migration_snapshot(&root).is_err());

        // Parent traversal path must be rejected.
        assert!(migration_snapshot_path(Path::new("../escape")).is_err());

        let _ = fs::remove_dir_all(root);
    }
}
