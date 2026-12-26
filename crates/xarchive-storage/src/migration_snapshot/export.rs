//! Portable v2 migration payload exporter.
//!
//! Exports all core business tables plus v0.5.0 ledger tables (`media_assets`,
//! `tg_deliveries`, `reconcile_runs`), normalizes relative paths to POSIX `/`,
//! and strictly excludes sensitive credentials (`bot_token`, `api_hash`,
//! `mtproto_session`, `*.session`, cookies, proxy auth, aria2 RPC secret).

use std::collections::HashMap;

use xarchive_core::{
    MigrationAutoTagRuleRecord, MigrationKnownAccountRecord, MigrationMediaAssetRecord,
    MigrationMediaRecord, MigrationPayload, MigrationReconcileRunRecord, MigrationSettingEntry,
    MigrationSettings, MigrationTagRecord, MigrationTelegramDeliveryRecord,
    MigrationTgDeliveryRecord, MigrationTweetRecord, MigrationUserNameRecord, MigrationUserRecord,
    MigrationWatchTargetRecord, is_allowed_migration_setting_key, is_forbidden_migration_secret,
    sanitize_proxy_for_migration,
};

use crate::asset_scanner::normalize_rel_path_str;
use crate::{Database, StorageError};

impl Database {
    /// Export all core business tables, v0.5.0 ledger tables, and allowlisted
    /// non-sensitive settings into a portable [`MigrationPayload`].
    pub fn export_migration_payload(
        &self,
        mut settings: MigrationSettings,
    ) -> Result<MigrationPayload, StorageError> {
        // Always sanitize proxy URL defensively even if caller forgot.
        settings.proxy.proxy = sanitize_proxy_for_migration(settings.proxy.proxy.as_deref());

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
                if is_allowed_migration_setting_key(&entry.key)
                    && !is_forbidden_migration_secret(&entry.value_json)
                {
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
                let archive_directory = archive_directory
                    .as_deref()
                    .and_then(|d| normalize_rel_path_str(d).ok())
                    .or(archive_directory);
                let media = media_stmt
                    .query_map([row_id], |m| {
                        let raw_rel: Option<String> = m.get(3)?;
                        let norm_rel = raw_rel
                            .as_deref()
                            .and_then(|p| normalize_rel_path_str(p).ok())
                            .or(raw_rel);
                        Ok(MigrationMediaRecord {
                            media_index: m.get(0)?,
                            x_media_id: m.get(1)?,
                            media_type: m.get(2)?,
                            relative_path: norm_rel,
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
                "SELECT kind, pattern, tag, enabled, created_at, target_chat_id, message_thread_id
                 FROM auto_tag_rules ORDER BY id ASC",
            )?;
            stmt.query_map([], |row| {
                Ok(MigrationAutoTagRuleRecord {
                    kind: row.get(0)?,
                    pattern: row.get(1)?,
                    tag: row.get(2)?,
                    enabled: row.get::<_, i64>(3)? != 0,
                    created_at: row.get(4)?,
                    target_chat_id: row.get(5)?,
                    message_thread_id: row.get(6)?,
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

        // Export confirmed Telegram outbox deliveries (`state = 'SENT'`).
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

        // Export v0.5.0 `media_assets` (with POSIX-normalized relative paths).
        let mut asset_id_to_index: HashMap<i64, i64> = HashMap::new();
        let media_assets = {
            let mut stmt = self.connection.prepare(
                "SELECT id, tweet_id, media_index, media_type, source_url, local_rel_path,
                        file_size, sha256, width, height, duration_ms, local_state,
                        created_at, updated_at
                 FROM media_assets
                 ORDER BY tweet_id ASC, media_index ASC",
            )?;
            let rows = stmt.query_map([], |row| {
                let id: i64 = row.get(0)?;
                let media_index: i64 = row.get(2)?;
                let raw_rel: Option<String> = row.get(5)?;
                let norm_rel = raw_rel
                    .as_deref()
                    .and_then(|p| normalize_rel_path_str(p).ok())
                    .or(raw_rel);
                Ok((
                    id,
                    media_index,
                    MigrationMediaAssetRecord {
                        tweet_id: row.get(1)?,
                        media_index,
                        media_type: row.get(3)?,
                        source_url: row.get(4)?,
                        local_rel_path: norm_rel,
                        file_size: row.get(6)?,
                        sha256: row.get(7)?,
                        width: row.get(8)?,
                        height: row.get(9)?,
                        duration_ms: row.get(10)?,
                        local_state: row.get(11)?,
                        created_at: row.get(12)?,
                        updated_at: row.get(13)?,
                    },
                ))
            })?;
            let mut out = Vec::new();
            for row in rows {
                let (id, media_index, record) = row?;
                asset_id_to_index.insert(id, media_index);
                out.push(record);
            }
            out
        };

        // Export v0.5.0 `tg_deliveries`.
        let tg_deliveries = {
            let mut stmt = self.connection.prepare(
                "SELECT tweet_id, media_asset_id, chat_id, message_id, media_group_id,
                        group_chunk_index, is_caption_carrier, upload_mode, file_unique_id,
                        caption_template_ver, delivery_state, source, sent_at, last_verified_at
                 FROM tg_deliveries
                 ORDER BY tweet_id ASC, group_chunk_index ASC, message_id ASC",
            )?;
            stmt.query_map([], |row| {
                let media_asset_id: Option<i64> = row.get(1)?;
                Ok(MigrationTgDeliveryRecord {
                    tweet_id: row.get(0)?,
                    media_index: media_asset_id.and_then(|id| asset_id_to_index.get(&id).copied()),
                    chat_id: row.get(2)?,
                    message_id: row.get(3)?,
                    media_group_id: row.get(4)?,
                    group_chunk_index: row.get(5)?,
                    is_caption_carrier: row.get::<_, i64>(6)? != 0,
                    upload_mode: row.get(7)?,
                    file_unique_id: row.get(8)?,
                    caption_template_ver: row.get(9)?,
                    delivery_state: row.get(10)?,
                    source: row.get(11)?,
                    sent_at: row.get(12)?,
                    last_verified_at: row.get(13)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?
        };

        // Export v0.5.0 `reconcile_runs`.
        let reconcile_runs = {
            let mut stmt = self.connection.prepare(
                "SELECT chat_id, provider_type, source_label, missing_count,
                        partial_count, duplicate_count, orphan_count, created_at
                 FROM reconcile_runs
                 ORDER BY id ASC",
            )?;
            stmt.query_map([], |row| {
                Ok(MigrationReconcileRunRecord {
                    chat_id: row.get(0)?,
                    provider_type: row.get(1)?,
                    source_label: row.get(2)?,
                    missing_count: row.get(3)?,
                    partial_count: row.get(4)?,
                    duplicate_count: row.get(5)?,
                    orphan_count: row.get(6)?,
                    created_at: row.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?
        };

        // Export `watch_targets` (strictly excluding runtime failure state,
        // browser/profile bindings, run history, and any credentials).
        let watch_targets = self
            .list_watch_targets()?
            .into_iter()
            .map(|target| MigrationWatchTargetRecord {
                source_type: "account".to_owned(),
                source_key: target.username.clone(),
                username: target.username,
                profile_url: target.profile_url,
                enabled: target.enabled,
                interval_minutes: target.interval_minutes,
                include_reposts: target.include_reposts,
                include_without_media: target.include_without_media,
                media_kind: target.media_kind,
                tags: target.tags,
                last_seen_tweet_id: target.last_seen_tweet_id,
                last_checked_at: target.last_checked_at,
                created_at: target.created_at,
                updated_at: target.updated_at,
            })
            .collect();

        Ok(MigrationPayload {
            settings,
            users,
            tweets,
            tags,
            auto_tag_rules,
            known_accounts,
            telegram_deliveries,
            media_assets,
            tg_deliveries,
            reconcile_runs,
            watch_targets,
        })
    }
}
