//! Three-layer ledger DAO (`media_assets`, `tg_deliveries`) and Batch 2
//! reconciliation/sync table accessors (`reconcile_runs`, `reconcile_issues`,
//! `remote_sync_cursors`).

use std::collections::HashSet;

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::{Database, StorageError};

pub const LOCAL_STATE_PRESENT: &str = "present";
pub const LOCAL_STATE_MISSING: &str = "missing";
pub const LOCAL_STATE_CORRUPTED: &str = "corrupted";

pub const DELIVERY_STATE_ACTIVE: &str = "active";
pub const DELIVERY_STATE_DELETED_REMOTE: &str = "deleted_remote";
pub const DELIVERY_STATE_DUPLICATE_MARKED: &str = "duplicate_marked";
pub const DELIVERY_STATE_SUPERSEDED: &str = "superseded";

pub const DELIVERY_SOURCE_BOT_PUSH: &str = "bot_push";
pub const DELIVERY_SOURCE_RECONCILE_IMPORT: &str = "reconcile_import";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaAssetRecord {
    pub id: i64,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpsertMediaAsset {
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
    pub now: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TgDeliveryRecord {
    pub id: i64,
    pub tweet_id: String,
    pub media_asset_id: Option<i64>,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewTgDelivery {
    pub tweet_id: String,
    pub media_asset_id: Option<i64>,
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TweetLedgerFlags {
    pub tweet_id: String,
    pub expected_media_count: i64,
    pub legacy_unverified_tg: bool,
    pub last_reconciled_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReconcileRunRecord {
    pub id: i64,
    pub chat_id: String,
    pub provider_type: String,
    pub source_label: Option<String>,
    pub missing_count: i64,
    pub partial_count: i64,
    pub duplicate_count: i64,
    pub orphan_count: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewReconcileRun {
    pub chat_id: String,
    pub provider_type: String,
    pub source_label: Option<String>,
    pub missing_count: i64,
    pub partial_count: i64,
    pub duplicate_count: i64,
    pub orphan_count: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReconcileIssueRecord {
    pub id: i64,
    pub run_id: i64,
    pub issue_type: String,
    pub tweet_id: Option<String>,
    pub chat_id: String,
    pub payload_json: Option<String>,
    pub resolution: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewReconcileIssue {
    pub run_id: i64,
    pub issue_type: String,
    pub tweet_id: Option<String>,
    pub chat_id: String,
    pub payload_json: Option<String>,
    pub resolution: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteSyncCursor {
    pub chat_id: String,
    pub provider_type: String,
    pub last_synced_msg_id: i64,
    pub updated_at: String,
}

impl Database {
    /// Return the current SQLite `PRAGMA user_version`.
    pub fn user_version(&self) -> Result<i64, StorageError> {
        crate::migrations::read_user_version(&self.connection)
    }

    /// Idempotently upsert one `media_assets` row keyed by `(tweet_id, media_index)`.
    ///
    /// Preserves an existing non-null `sha256` when the incoming `sha256` is
    /// `None` and `file_size` is unchanged (so fast rescans never wipe cached
    /// digests).
    pub fn upsert_media_asset(&self, asset: &UpsertMediaAsset) -> Result<i64, StorageError> {
        self.connection.execute(
            "INSERT INTO media_assets (
                tweet_id, media_index, media_type, source_url, local_rel_path,
                file_size, sha256, width, height, duration_ms, local_state,
                created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?12)
             ON CONFLICT(tweet_id, media_index) DO UPDATE SET
                media_type = excluded.media_type,
                source_url = COALESCE(excluded.source_url, media_assets.source_url),
                local_rel_path = COALESCE(excluded.local_rel_path, media_assets.local_rel_path),
                file_size = excluded.file_size,
                sha256 = CASE
                    WHEN excluded.sha256 IS NOT NULL THEN excluded.sha256
                    WHEN media_assets.file_size IS excluded.file_size THEN media_assets.sha256
                    ELSE NULL
                END,
                width = COALESCE(excluded.width, media_assets.width),
                height = COALESCE(excluded.height, media_assets.height),
                duration_ms = COALESCE(excluded.duration_ms, media_assets.duration_ms),
                local_state = excluded.local_state,
                updated_at = excluded.updated_at",
            params![
                asset.tweet_id,
                asset.media_index,
                asset.media_type,
                asset.source_url,
                asset.local_rel_path,
                asset.file_size,
                asset.sha256,
                asset.width,
                asset.height,
                asset.duration_ms,
                asset.local_state,
                asset.now,
            ],
        )?;
        let id: i64 = self.connection.query_row(
            "SELECT id FROM media_assets WHERE tweet_id = ?1 AND media_index = ?2",
            params![asset.tweet_id, asset.media_index],
            |row| row.get(0),
        )?;
        Ok(id)
    }

    pub fn get_media_asset(&self, asset_id: i64) -> Result<Option<MediaAssetRecord>, StorageError> {
        self.connection
            .query_row(
                "SELECT id, tweet_id, media_index, media_type, source_url, local_rel_path,
                        file_size, sha256, width, height, duration_ms, local_state,
                        created_at, updated_at
                 FROM media_assets WHERE id = ?1",
                [asset_id],
                map_media_asset_row,
            )
            .optional()
            .map_err(StorageError::from)
    }

    pub fn list_media_assets_for_tweet(
        &self,
        tweet_id: &str,
    ) -> Result<Vec<MediaAssetRecord>, StorageError> {
        let mut stmt = self.connection.prepare(
            "SELECT id, tweet_id, media_index, media_type, source_url, local_rel_path,
                    file_size, sha256, width, height, duration_ms, local_state,
                    created_at, updated_at
             FROM media_assets
             WHERE tweet_id = ?1
             ORDER BY media_index ASC",
        )?;
        let rows = stmt.query_map([tweet_id], map_media_asset_row)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn list_all_media_assets(&self) -> Result<Vec<MediaAssetRecord>, StorageError> {
        let mut stmt = self.connection.prepare(
            "SELECT id, tweet_id, media_index, media_type, source_url, local_rel_path,
                    file_size, sha256, width, height, duration_ms, local_state,
                    created_at, updated_at
             FROM media_assets
             ORDER BY tweet_id ASC, media_index ASC",
        )?;
        let rows = stmt.query_map([], map_media_asset_row)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub(crate) fn list_all_legacy_media_for_scan(
        &self,
    ) -> Result<Vec<LegacyMediaScanRow>, StorageError> {
        let mut stmt = self.connection.prepare(
            "SELECT t.tweet_id, t.archive_directory, m.media_index, m.media_type,
                    m.relative_path, m.size_bytes
             FROM media m
             JOIN tweets t ON t.id = m.tweet_id
             ORDER BY t.tweet_id ASC, m.media_index ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(LegacyMediaScanRow {
                tweet_id: row.get(0)?,
                archive_directory: row.get(1)?,
                media_index: row.get(2)?,
                media_type: row.get(3)?,
                relative_path: row.get(4)?,
                size_bytes: row.get(5)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn update_media_asset_sha256(
        &self,
        asset_id: i64,
        sha256: &str,
        updated_at: &str,
    ) -> Result<(), StorageError> {
        self.connection.execute(
            "UPDATE media_assets SET sha256 = ?1, updated_at = ?2 WHERE id = ?3",
            params![sha256, updated_at, asset_id],
        )?;
        Ok(())
    }

    pub fn set_tweet_expected_media_count(
        &self,
        tweet_id: &str,
        expected_count: i64,
    ) -> Result<(), StorageError> {
        self.connection.execute(
            "UPDATE tweets SET expected_media_count = ?1 WHERE tweet_id = ?2",
            params![expected_count.max(0), tweet_id],
        )?;
        Ok(())
    }

    pub fn tweet_string_id_by_row_id(&self, row_id: i64) -> Result<Option<String>, StorageError> {
        self.connection
            .query_row(
                "SELECT tweet_id FROM tweets WHERE id = ?1",
                [row_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(StorageError::from)
    }

    pub fn get_tweet_ledger_flags(
        &self,
        tweet_id: &str,
    ) -> Result<Option<TweetLedgerFlags>, StorageError> {
        self.connection
            .query_row(
                "SELECT tweet_id, expected_media_count, legacy_unverified_tg, last_reconciled_at
                 FROM tweets WHERE tweet_id = ?1",
                [tweet_id],
                |row| {
                    Ok(TweetLedgerFlags {
                        tweet_id: row.get(0)?,
                        expected_media_count: row.get(1)?,
                        legacy_unverified_tg: row.get::<_, i64>(2)? != 0,
                        last_reconciled_at: row.get(3)?,
                    })
                },
            )
            .optional()
            .map_err(StorageError::from)
    }

    /// Query all `media_asset_id`s that already have an `active` delivery in
    /// `tg_deliveries` for `(tweet_id, chat_id)`.
    pub fn list_active_delivered_media_asset_ids(
        &self,
        tweet_id: &str,
        chat_id: &str,
    ) -> Result<HashSet<i64>, StorageError> {
        let mut stmt = self.connection.prepare(
            "SELECT media_asset_id
             FROM tg_deliveries
             WHERE tweet_id = ?1
               AND chat_id = ?2
               AND delivery_state = 'active'
               AND media_asset_id IS NOT NULL",
        )?;
        let rows = stmt.query_map(params![tweet_id, chat_id], |row| row.get::<_, i64>(0))?;
        let mut set = HashSet::new();
        for id in rows {
            set.insert(id?);
        }
        Ok(set)
    }

    /// Record a Telegram delivery row into `tg_deliveries` with strong
    /// idempotency:
    /// - If `(chat_id, message_id)` already exists, returns `Ok(None)`.
    /// - If `delivery_state == "active"` and `media_asset_id` is `Some(aid)`
    ///   and an `active` row for `(chat_id, aid)` already exists, returns
    ///   `Ok(None)` without erroring.
    /// - Historical non-active rows (e.g. `deleted_remote`) never block a new
    ///   `active` re-upload row.
    pub fn record_tg_delivery(
        &self,
        delivery: &NewTgDelivery,
    ) -> Result<Option<i64>, StorageError> {
        let existing_msg: Option<i64> = self
            .connection
            .query_row(
                "SELECT id FROM tg_deliveries WHERE chat_id = ?1 AND message_id = ?2",
                params![delivery.chat_id, delivery.message_id],
                |row| row.get(0),
            )
            .optional()?;
        if existing_msg.is_some() {
            return Ok(None);
        }

        if delivery.delivery_state == DELIVERY_STATE_ACTIVE
            && let Some(asset_id) = delivery.media_asset_id
        {
            let existing_active: Option<i64> = self
                .connection
                .query_row(
                    "SELECT id FROM tg_deliveries
                     WHERE chat_id = ?1 AND media_asset_id = ?2 AND delivery_state = 'active'",
                    params![delivery.chat_id, asset_id],
                    |row| row.get(0),
                )
                .optional()?;
            if existing_active.is_some() {
                return Ok(None);
            }
        }

        self.connection.execute(
            "INSERT INTO tg_deliveries (
                tweet_id, media_asset_id, chat_id, message_id, media_group_id,
                group_chunk_index, is_caption_carrier, upload_mode, file_unique_id,
                caption_template_ver, delivery_state, source, sent_at, last_verified_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                delivery.tweet_id,
                delivery.media_asset_id,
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
        Ok(Some(self.connection.last_insert_rowid()))
    }

    pub fn record_tg_deliveries_batch(
        &self,
        deliveries: &[NewTgDelivery],
    ) -> Result<usize, StorageError> {
        let mut inserted = 0;
        for delivery in deliveries {
            if self.record_tg_delivery(delivery)?.is_some() {
                inserted += 1;
            }
        }
        Ok(inserted)
    }

    pub fn list_tg_deliveries_for_tweet(
        &self,
        tweet_id: &str,
        chat_id: Option<&str>,
    ) -> Result<Vec<TgDeliveryRecord>, StorageError> {
        let mut out = Vec::new();
        if let Some(chat_id) = chat_id {
            let mut stmt = self.connection.prepare(
                "SELECT id, tweet_id, media_asset_id, chat_id, message_id, media_group_id,
                        group_chunk_index, is_caption_carrier, upload_mode, file_unique_id,
                        caption_template_ver, delivery_state, source, sent_at, last_verified_at
                 FROM tg_deliveries
                 WHERE tweet_id = ?1 AND chat_id = ?2
                 ORDER BY group_chunk_index ASC, message_id ASC, id ASC",
            )?;
            let rows = stmt.query_map(params![tweet_id, chat_id], map_tg_delivery_row)?;
            for row in rows {
                out.push(row?);
            }
        } else {
            let mut stmt = self.connection.prepare(
                "SELECT id, tweet_id, media_asset_id, chat_id, message_id, media_group_id,
                        group_chunk_index, is_caption_carrier, upload_mode, file_unique_id,
                        caption_template_ver, delivery_state, source, sent_at, last_verified_at
                 FROM tg_deliveries
                 WHERE tweet_id = ?1
                 ORDER BY group_chunk_index ASC, message_id ASC, id ASC",
            )?;
            let rows = stmt.query_map([tweet_id], map_tg_delivery_row)?;
            for row in rows {
                out.push(row?);
            }
        }
        Ok(out)
    }

    pub fn list_tg_deliveries_for_chat(
        &self,
        chat_id: &str,
    ) -> Result<Vec<TgDeliveryRecord>, StorageError> {
        let mut stmt = self.connection.prepare(
            "SELECT id, tweet_id, media_asset_id, chat_id, message_id, media_group_id,
                    group_chunk_index, is_caption_carrier, upload_mode, file_unique_id,
                    caption_template_ver, delivery_state, source, sent_at, last_verified_at
             FROM tg_deliveries
             WHERE chat_id = ?1
             ORDER BY message_id ASC, id ASC",
        )?;
        let rows = stmt.query_map([chat_id], map_tg_delivery_row)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn update_tg_delivery_state(
        &self,
        delivery_id: i64,
        delivery_state: &str,
        last_verified_at: Option<&str>,
    ) -> Result<(), StorageError> {
        self.connection.execute(
            "UPDATE tg_deliveries
             SET delivery_state = ?1,
                 last_verified_at = COALESCE(?2, last_verified_at)
             WHERE id = ?3",
            params![delivery_state, last_verified_at, delivery_id],
        )?;
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Batch 2 reconciliation hooks
    // -----------------------------------------------------------------------

    /// List `tweet_id`s marked as `legacy_unverified_tg = 1` for Batch 2
    /// `result.json` reconciliation backfill.
    pub fn list_legacy_unverified_tg_tweets(
        &self,
        limit: usize,
    ) -> Result<Vec<String>, StorageError> {
        let mut stmt = self.connection.prepare(
            "SELECT tweet_id FROM tweets
             WHERE legacy_unverified_tg = 1
             ORDER BY id ASC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map([limit as i64], |row| row.get::<_, String>(0))?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Mark a tweet as reconciled (and optionally clear `legacy_unverified_tg`).
    pub fn mark_tweet_reconciled(
        &self,
        tweet_id: &str,
        reconciled_at: &str,
        clear_legacy_flag: bool,
    ) -> Result<(), StorageError> {
        if clear_legacy_flag {
            self.connection.execute(
                "UPDATE tweets
                 SET last_reconciled_at = ?1, legacy_unverified_tg = 0
                 WHERE tweet_id = ?2",
                params![reconciled_at, tweet_id],
            )?;
        } else {
            self.connection.execute(
                "UPDATE tweets SET last_reconciled_at = ?1 WHERE tweet_id = ?2",
                params![reconciled_at, tweet_id],
            )?;
        }
        Ok(())
    }

    pub fn insert_reconcile_run(&self, run: &NewReconcileRun) -> Result<i64, StorageError> {
        self.connection.execute(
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
        Ok(self.connection.last_insert_rowid())
    }

    pub fn list_reconcile_runs(
        &self,
        limit: usize,
    ) -> Result<Vec<ReconcileRunRecord>, StorageError> {
        let mut stmt = self.connection.prepare(
            "SELECT id, chat_id, provider_type, source_label, missing_count,
                    partial_count, duplicate_count, orphan_count, created_at
             FROM reconcile_runs
             ORDER BY id DESC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map([limit as i64], |row| {
            Ok(ReconcileRunRecord {
                id: row.get(0)?,
                chat_id: row.get(1)?,
                provider_type: row.get(2)?,
                source_label: row.get(3)?,
                missing_count: row.get(4)?,
                partial_count: row.get(5)?,
                duplicate_count: row.get(6)?,
                orphan_count: row.get(7)?,
                created_at: row.get(8)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn get_reconcile_run(
        &self,
        run_id: i64,
    ) -> Result<Option<ReconcileRunRecord>, StorageError> {
        self.connection
            .query_row(
                "SELECT id, chat_id, provider_type, source_label, missing_count,
                        partial_count, duplicate_count, orphan_count, created_at
                 FROM reconcile_runs
                 WHERE id = ?1",
                [run_id],
                |row| {
                    Ok(ReconcileRunRecord {
                        id: row.get(0)?,
                        chat_id: row.get(1)?,
                        provider_type: row.get(2)?,
                        source_label: row.get(3)?,
                        missing_count: row.get(4)?,
                        partial_count: row.get(5)?,
                        duplicate_count: row.get(6)?,
                        orphan_count: row.get(7)?,
                        created_at: row.get(8)?,
                    })
                },
            )
            .optional()
            .map_err(StorageError::from)
    }

    pub fn list_reconcile_issues(
        &self,
        run_id: i64,
        issue_type: Option<&str>,
        resolution: Option<&str>,
    ) -> Result<Vec<ReconcileIssueRecord>, StorageError> {
        let mut stmt = self.connection.prepare(
            "SELECT id, run_id, issue_type, tweet_id, chat_id, payload_json, resolution
             FROM reconcile_issues
             WHERE run_id = ?1
               AND (?2 IS NULL OR issue_type = ?2)
               AND (?3 IS NULL OR COALESCE(resolution, 'open') = ?3)
             ORDER BY id ASC",
        )?;
        let rows = stmt.query_map(params![run_id, issue_type, resolution], |row| {
            Ok(ReconcileIssueRecord {
                id: row.get(0)?,
                run_id: row.get(1)?,
                issue_type: row.get(2)?,
                tweet_id: row.get(3)?,
                chat_id: row.get(4)?,
                payload_json: row.get(5)?,
                resolution: row.get(6)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn update_reconcile_issue_resolution(
        &self,
        issue_ids: &[i64],
        resolution: &str,
    ) -> Result<usize, StorageError> {
        let mut updated = 0usize;
        for &issue_id in issue_ids {
            updated += self.connection.execute(
                "UPDATE reconcile_issues SET resolution = ?1 WHERE id = ?2",
                params![resolution, issue_id],
            )?;
        }
        Ok(updated)
    }

    pub fn insert_reconcile_issue(&self, issue: &NewReconcileIssue) -> Result<i64, StorageError> {
        self.connection.execute(
            "INSERT INTO reconcile_issues (
                run_id, issue_type, tweet_id, chat_id, payload_json, resolution
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                issue.run_id,
                issue.issue_type,
                issue.tweet_id,
                issue.chat_id,
                issue.payload_json,
                issue.resolution,
            ],
        )?;
        Ok(self.connection.last_insert_rowid())
    }

    pub fn upsert_remote_sync_cursor(&self, cursor: &RemoteSyncCursor) -> Result<(), StorageError> {
        self.connection.execute(
            "INSERT INTO remote_sync_cursors (chat_id, provider_type, last_synced_msg_id, updated_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(chat_id, provider_type) DO UPDATE SET
                last_synced_msg_id = excluded.last_synced_msg_id,
                updated_at = excluded.updated_at",
            params![
                cursor.chat_id,
                cursor.provider_type,
                cursor.last_synced_msg_id,
                cursor.updated_at,
            ],
        )?;
        Ok(())
    }

    pub fn get_remote_sync_cursor(
        &self,
        chat_id: &str,
        provider_type: &str,
    ) -> Result<Option<RemoteSyncCursor>, StorageError> {
        self.connection
            .query_row(
                "SELECT chat_id, provider_type, last_synced_msg_id, updated_at
                 FROM remote_sync_cursors
                 WHERE chat_id = ?1 AND provider_type = ?2",
                params![chat_id, provider_type],
                |row| {
                    Ok(RemoteSyncCursor {
                        chat_id: row.get(0)?,
                        provider_type: row.get(1)?,
                        last_synced_msg_id: row.get(2)?,
                        updated_at: row.get(3)?,
                    })
                },
            )
            .optional()
            .map_err(StorageError::from)
    }
}

#[derive(Debug, Clone)]
pub(crate) struct LegacyMediaScanRow {
    pub tweet_id: String,
    pub archive_directory: Option<String>,
    pub media_index: i64,
    pub media_type: String,
    pub relative_path: Option<String>,
    pub size_bytes: Option<i64>,
}

fn map_media_asset_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<MediaAssetRecord> {
    Ok(MediaAssetRecord {
        id: row.get(0)?,
        tweet_id: row.get(1)?,
        media_index: row.get(2)?,
        media_type: row.get(3)?,
        source_url: row.get(4)?,
        local_rel_path: row.get(5)?,
        file_size: row.get(6)?,
        sha256: row.get(7)?,
        width: row.get(8)?,
        height: row.get(9)?,
        duration_ms: row.get(10)?,
        local_state: row.get(11)?,
        created_at: row.get(12)?,
        updated_at: row.get(13)?,
    })
}

fn map_tg_delivery_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<TgDeliveryRecord> {
    Ok(TgDeliveryRecord {
        id: row.get(0)?,
        tweet_id: row.get(1)?,
        media_asset_id: row.get(2)?,
        chat_id: row.get(3)?,
        message_id: row.get(4)?,
        media_group_id: row.get(5)?,
        group_chunk_index: row.get(6)?,
        is_caption_carrier: row.get::<_, i64>(7)? != 0,
        upload_mode: row.get(8)?,
        file_unique_id: row.get(9)?,
        caption_template_ver: row.get(10)?,
        delivery_state: row.get(11)?,
        source: row.get(12)?,
        sent_at: row.get(13)?,
        last_verified_at: row.get(14)?,
    })
}
