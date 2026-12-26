//! Version-routed migration snapshot importer and [`V04ToV05SnapshotAdapter`].
//!
//! Routing rules:
//! - `schema_version == 1` (or omitted in v0.4.x JSON): routes to
//!   [`V04ToV05SnapshotAdapter`], which losslessly imports business tables,
//!   flags historically Telegram-pushed tweets with `legacy_unverified_tg = 1`
//!   (never fabricating `message_id = 0`), and rebuilds `media_assets` +
//!   `expected_media_count` via [`crate::asset_scanner::rebuild_media_assets`].
//! - `schema_version == 2`: restores all business tables + three-layer ledger
//!   (`media_assets`, `tg_deliveries`, `reconcile_runs`), and refreshes
//!   `local_state` against the current machine's `archive_root`.
//! - `schema_version > 2`: safely rejects with a clear upgrade-required error
//!   without mutating the database.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use rusqlite::{OptionalExtension, Transaction, params};
use xarchive_core::{
    ARCHIVE_MIGRATION_SCHEMA_VERSION, ARCHIVE_MIGRATION_SCHEMA_VERSION_V1,
    MigrationSnapshotEnvelope, is_allowed_migration_setting_key, is_forbidden_migration_secret,
};

use crate::asset_scanner::{
    normalize_rel_path_str, rebuild_media_assets, refresh_media_assets_local_state,
};
use crate::database::watch::{
    MAX_WATCH_TARGET_INTERVAL_MINUTES, MIN_WATCH_TARGET_INTERVAL_MINUTES, normalize_watch_source,
    pick_newer_tweet_id,
};
use crate::{Database, StorageError};

use super::{
    MigrationImportReport, SETTING_MIGRATION_LAST_IMPORTED_ID, compute_migration_payload_sha256,
};

/// Adapter responsible for importing legacy `v0.4.x` (`schema_version == 1` or
/// missing) snapshots into a `v0.5.0` database.
pub struct V04ToV05SnapshotAdapter;

impl V04ToV05SnapshotAdapter {
    /// Flag every tweet that had a confirmed `SENT` delivery in the legacy
    /// snapshot with `legacy_unverified_tg = 1` (unless it already has a
    /// verified `tg_deliveries` row), without fabricating `message_id = 0`.
    fn flag_legacy_telegram_tweets(
        tx: &Transaction<'_>,
        envelope: &MigrationSnapshotEnvelope,
    ) -> Result<usize, StorageError> {
        let mut legacy_tweet_ids: HashSet<&str> = HashSet::new();
        for delivery in &envelope.payload.telegram_deliveries {
            legacy_tweet_ids.insert(delivery.tweet_id.as_str());
        }
        let mut flagged = 0usize;
        for tweet_id in legacy_tweet_ids {
            let updated = tx.execute(
                "UPDATE tweets
                 SET legacy_unverified_tg = 1
                 WHERE tweet_id = ?1
                   AND NOT EXISTS (
                       SELECT 1 FROM tg_deliveries d WHERE d.tweet_id = tweets.tweet_id
                   )",
                [tweet_id],
            )?;
            flagged += updated;
        }
        Ok(flagged)
    }
}

impl Database {
    /// Idempotently merge a verified [`MigrationSnapshotEnvelope`] into this
    /// database inside a single SQLite transaction (without disk scan).
    pub fn import_migration_snapshot(
        &self,
        envelope: &MigrationSnapshotEnvelope,
        now: &str,
    ) -> Result<MigrationImportReport, StorageError> {
        self.import_migration_snapshot_inner(envelope, None, now)
    }

    /// Idempotently merge a verified [`MigrationSnapshotEnvelope`] into this
    /// database and synchronize `media_assets` against `archive_root`:
    /// - For v0.4.x (`schema_version == 1`): automatically invokes
    ///   [`rebuild_media_assets`] to populate `media_assets` & `expected_media_count`.
    /// - For v0.5.0 (`schema_version == 2`): invokes
    ///   [`refresh_media_assets_local_state`] to validate `local_rel_path` on
    ///   this machine's `archive_root`.
    pub fn import_migration_snapshot_with_archive_root(
        &self,
        envelope: &MigrationSnapshotEnvelope,
        archive_root: &Path,
        now: &str,
    ) -> Result<MigrationImportReport, StorageError> {
        self.import_migration_snapshot_inner(envelope, Some(archive_root), now)
    }

    fn import_migration_snapshot_inner(
        &self,
        envelope: &MigrationSnapshotEnvelope,
        archive_root: Option<&Path>,
        now: &str,
    ) -> Result<MigrationImportReport, StorageError> {
        if envelope.schema_version > ARCHIVE_MIGRATION_SCHEMA_VERSION {
            return Err(StorageError::InvalidMetadata(format!(
                "当前应用版本过旧，无法导入 schema_version={} 的迁移快照（最高支持 schema_version={}），请升级 Tw2TG 后重试",
                envelope.schema_version, ARCHIVE_MIGRATION_SCHEMA_VERSION
            )));
        }
        if envelope.schema_version == 0 {
            return Err(StorageError::InvalidMetadata(
                "unsupported migration snapshot schema_version: 0".to_owned(),
            ));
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

        // 3. Merge tweets, legacy media, and tweet_tags.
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

            let expected_media = tweet.media.len() as i64;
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
                                expected_media_count = CASE WHEN expected_media_count = 0 THEN ?10 ELSE expected_media_count END,
                                updated_at = ?11
                             WHERE id = ?12",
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
                                expected_media,
                                tweet.updated_at,
                                row_id,
                            ],
                        )?;
                        report.tweets_imported += 1;
                    } else {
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
                            updated_at, reply_to_tweet_id, quoted_tweet_id, local_media_purged_at,
                            expected_media_count
                         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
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
                            expected_media,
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
                "INSERT OR IGNORE INTO auto_tag_rules (kind, pattern, tag, enabled, created_at, target_chat_id, message_thread_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    rule.kind,
                    rule.pattern,
                    rule.tag,
                    if rule.enabled { 1 } else { 0 },
                    rule.created_at,
                    rule.target_chat_id,
                    rule.message_thread_id,
                ],
            )?;
            if inserted > 0 {
                report.rules_imported += 1;
            }
        }

        // 5. Merge confirmed Telegram outbox facts (`state = 'SENT'`).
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

        // 6. Version-specific ledger handling:
        if envelope.schema_version == ARCHIVE_MIGRATION_SCHEMA_VERSION_V1 {
            // v0.4.x legacy snapshot -> V04ToV05SnapshotAdapter
            report.legacy_tg_flagged =
                V04ToV05SnapshotAdapter::flag_legacy_telegram_tweets(&tx, envelope)?;
        } else {
            // v0.5.0 schema_version == 2 -> restore media_assets, tg_deliveries, reconcile_runs
            let mut asset_key_to_id: HashMap<(String, i64), i64> = HashMap::new();
            for asset in &envelope.payload.media_assets {
                let norm_rel = asset
                    .local_rel_path
                    .as_deref()
                    .and_then(|p| normalize_rel_path_str(p).ok())
                    .or_else(|| asset.local_rel_path.clone());
                let inserted = tx.execute(
                    "INSERT INTO media_assets (
                        tweet_id, media_index, media_type, source_url, local_rel_path,
                        file_size, sha256, width, height, duration_ms, local_state,
                        created_at, updated_at
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
                     ON CONFLICT(tweet_id, media_index) DO UPDATE SET
                        media_type = excluded.media_type,
                        source_url = COALESCE(excluded.source_url, media_assets.source_url),
                        local_rel_path = COALESCE(excluded.local_rel_path, media_assets.local_rel_path),
                        file_size = COALESCE(excluded.file_size, media_assets.file_size),
                        sha256 = COALESCE(excluded.sha256, media_assets.sha256),
                        local_state = excluded.local_state,
                        updated_at = excluded.updated_at",
                    params![
                        asset.tweet_id,
                        asset.media_index,
                        asset.media_type,
                        asset.source_url,
                        norm_rel,
                        asset.file_size,
                        asset.sha256,
                        asset.width,
                        asset.height,
                        asset.duration_ms,
                        asset.local_state,
                        asset.created_at,
                        asset.updated_at,
                    ],
                )?;
                if inserted > 0 {
                    report.media_assets_imported += 1;
                }
                let asset_id: i64 = tx.query_row(
                    "SELECT id FROM media_assets WHERE tweet_id = ?1 AND media_index = ?2",
                    params![asset.tweet_id, asset.media_index],
                    |row| row.get(0),
                )?;
                asset_key_to_id.insert((asset.tweet_id.clone(), asset.media_index), asset_id);
            }

            for delivery in &envelope.payload.tg_deliveries {
                let media_asset_id = delivery.media_index.and_then(|idx| {
                    asset_key_to_id
                        .get(&(delivery.tweet_id.clone(), idx))
                        .copied()
                        .or_else(|| {
                            tx.query_row(
                                "SELECT id FROM media_assets WHERE tweet_id = ?1 AND media_index = ?2",
                                params![delivery.tweet_id, idx],
                                |row| row.get(0),
                            )
                            .optional()
                            .ok()
                            .flatten()
                        })
                });
                let inserted = tx.execute(
                    "INSERT OR IGNORE INTO tg_deliveries (
                        tweet_id, media_asset_id, chat_id, message_id, media_group_id,
                        group_chunk_index, is_caption_carrier, upload_mode, file_unique_id,
                        caption_template_ver, delivery_state, source, sent_at, last_verified_at
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
                    params![
                        delivery.tweet_id,
                        media_asset_id,
                        delivery.chat_id,
                        delivery.message_id,
                        delivery.media_group_id,
                        delivery.group_chunk_index,
                        if delivery.is_caption_carrier { 1 } else { 0 },
                        delivery.upload_mode,
                        delivery.file_unique_id,
                        delivery.caption_template_ver,
                        delivery.delivery_state,
                        delivery.source,
                        delivery.sent_at,
                        delivery.last_verified_at,
                    ],
                )?;
                if inserted > 0 {
                    report.tg_deliveries_imported += 1;
                }
            }

            for run in &envelope.payload.reconcile_runs {
                tx.execute(
                    "INSERT INTO reconcile_runs (
                        chat_id, provider_type, source_label, missing_count,
                        partial_count, duplicate_count, orphan_count, created_at
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    params![
                        run.chat_id,
                        run.provider_type,
                        run.source_label,
                        run.missing_count,
                        run.partial_count,
                        run.duplicate_count,
                        run.orphan_count,
                        run.created_at,
                    ],
                )?;
            }

            // Merge portable `watch_targets` with anti-storm `next_run_at` stagger.
            let startup_delay_seconds = envelope
                .payload
                .settings
                .watch
                .as_ref()
                .and_then(|v| v.get("startup_delay_seconds"))
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(90)
                .clamp(10, 600);
            let mut enabled_stagger_index: u64 = 0;
            for target in &envelope.payload.watch_targets {
                let raw_profile = if target.profile_url.trim().is_empty() {
                    format!(
                        "https://x.com/{}",
                        target.username.trim().trim_start_matches('@')
                    )
                } else {
                    target.profile_url.clone()
                };
                let Ok((source_type, source_key, username, profile_url, default_id)) =
                    normalize_watch_source(
                        Some(&target.source_type),
                        Some(&target.source_key),
                        &target.username,
                        &raw_profile,
                    )
                else {
                    continue;
                };
                let existing: Option<(String, Option<String>, Option<String>)> = tx
                    .query_row(
                        "SELECT id, last_seen_tweet_id, last_checked_at
                         FROM watch_targets WHERE source_type = ?1 AND source_key = ?2",
                        params![&source_type, &source_key],
                        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                    )
                    .optional()?;

                if let Some((existing_id, existing_tweet_id, existing_checked_at)) = existing {
                    let merged_tweet_id = pick_newer_tweet_id(
                        existing_tweet_id.as_deref(),
                        target.last_seen_tweet_id.as_deref(),
                    );
                    let merged_checked_at = match (
                        existing_checked_at.as_deref(),
                        target.last_checked_at.as_deref(),
                    ) {
                        (Some(a), Some(b)) => Some(if b > a { b } else { a }.to_owned()),
                        (Some(a), None) => Some(a.to_owned()),
                        (None, Some(b)) => Some(b.to_owned()),
                        (None, None) => None,
                    };
                    tx.execute(
                        "UPDATE watch_targets SET
                            last_seen_tweet_id = ?2,
                            last_checked_at = ?3,
                            updated_at = ?4
                         WHERE id = ?1",
                        params![existing_id, merged_tweet_id, merged_checked_at, now],
                    )?;
                } else {
                    let interval_minutes = target.interval_minutes.clamp(
                        MIN_WATCH_TARGET_INTERVAL_MINUTES,
                        MAX_WATCH_TARGET_INTERVAL_MINUTES,
                    );
                    let tags_json = serde_json::to_string(&target.tags)?;
                    let media_kind = target
                        .media_kind
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned);
                    let next_run_at = if target.enabled {
                        let offset_seconds =
                            startup_delay_seconds.saturating_add(enabled_stagger_index * 60);
                        enabled_stagger_index += 1;
                        let modifier = format!("+{offset_seconds} seconds");
                        let computed: Option<String> = tx
                            .query_row(
                                "SELECT strftime('%Y-%m-%dT%H:%M:%SZ', ?1, ?2)",
                                params![now, modifier],
                                |row| row.get(0),
                            )
                            .optional()?
                            .flatten();
                        computed.or_else(|| Some(now.to_owned()))
                    } else {
                        None
                    };
                    let created_at = if target.created_at.trim().is_empty() {
                        now
                    } else {
                        target.created_at.as_str()
                    };
                    let updated_at = if target.updated_at.trim().is_empty() {
                        now
                    } else {
                        target.updated_at.as_str()
                    };
                    let inserted = tx.execute(
                        "INSERT OR IGNORE INTO watch_targets (
                            id, source_type, source_key, username, profile_url, enabled, interval_minutes,
                            include_reposts, include_without_media, media_kind, tags_json,
                            browser, profile, last_seen_tweet_id, last_checked_at, next_run_at,
                            consecutive_failures, paused_reason, last_error_code, last_error_message,
                            last_new_count, last_batch_id, created_at, updated_at
                         ) VALUES (
                            ?1, ?2, ?3, ?4, ?5, ?6, ?7,
                            ?8, ?9, ?10, ?11,
                            NULL, NULL, ?12, ?13, ?14,
                            0, NULL, NULL, NULL,
                            0, NULL, ?15, ?16
                         )",
                        params![
                            default_id,
                            source_type,
                            source_key,
                            username,
                            profile_url,
                            i64::from(target.enabled),
                            i64::from(interval_minutes),
                            i64::from(target.include_reposts),
                            i64::from(target.include_without_media),
                            media_kind,
                            tags_json,
                            target.last_seen_tweet_id,
                            target.last_checked_at,
                            next_run_at,
                            created_at,
                            updated_at,
                        ],
                    )?;
                    if inserted > 0 {
                        report.watch_targets_imported += 1;
                    }
                }
            }
        }

        // 7. Merge allowlisted non-sensitive settings_meta entries.
        for entry in &envelope.payload.settings.extra_settings {
            if is_allowed_migration_setting_key(&entry.key)
                && !is_forbidden_migration_secret(&entry.value_json)
            {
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

        // 8. Record imported snapshot cursor (valid JSON string).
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

        // 9. Post-commit disk synchronization against `archive_root`.
        if let Some(root) = archive_root {
            if envelope.schema_version == ARCHIVE_MIGRATION_SCHEMA_VERSION_V1 {
                let scan = rebuild_media_assets(self, root, now)?;
                report.media_assets_imported += scan.assets_upserted;
            } else {
                let _ = refresh_media_assets_local_state(self, root, now)?;
            }
        }

        Ok(report)
    }
}
