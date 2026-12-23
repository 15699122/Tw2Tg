use rusqlite::{OptionalExtension, params_from_iter, types::Value};

use crate::{Database, StorageError};

use super::{
    AuthorStorageStat, DeletedArchivedTweet, LibraryStorageStats, PurgeCandidateMediaItem,
    PurgeCandidateTweet,
};

impl Database {
    /// Compute storage usage grouped by author and Telegram delivery state.
    pub fn library_storage_stats(&self) -> Result<LibraryStorageStats, StorageError> {
        let mut stats = LibraryStorageStats::default();
        let (total_tweets, purged_tweets, sent_unpurged, pending_tweets, unsent_tweets): (
            i64,
            i64,
            i64,
            i64,
            i64,
        ) = self.connection.query_row(
            "SELECT
                 COUNT(*),
                 COALESCE(SUM(CASE WHEN t.local_media_purged_at IS NOT NULL THEN 1 ELSE 0 END), 0),
                 COALESCE(SUM(CASE WHEN t.local_media_purged_at IS NULL AND (
                     EXISTS (SELECT 1 FROM telegram_outbox o WHERE o.tweet_id = t.id AND o.state = 'SENT' AND o.telegram_message_id IS NOT NULL AND o.telegram_message_id != '')
                     OR EXISTS (SELECT 1 FROM tg_deliveries d WHERE d.tweet_id = t.tweet_id AND d.delivery_state = 'active' AND d.message_id > 0)
                 ) THEN 1 ELSE 0 END), 0),
                 COALESCE(SUM(CASE WHEN t.local_media_purged_at IS NULL AND EXISTS (
                     SELECT 1 FROM telegram_outbox o WHERE o.tweet_id = t.id AND o.state IN ('QUEUED', 'IN_FLIGHT', 'RETRY_WAIT')
                 ) THEN 1 ELSE 0 END), 0),
                 COALESCE(SUM(CASE WHEN t.local_media_purged_at IS NULL
                     AND NOT EXISTS (SELECT 1 FROM telegram_outbox o WHERE o.tweet_id = t.id AND o.state IN ('SENT', 'QUEUED', 'IN_FLIGHT', 'RETRY_WAIT'))
                     AND NOT EXISTS (SELECT 1 FROM tg_deliveries d WHERE d.tweet_id = t.tweet_id AND d.delivery_state = 'active' AND d.message_id > 0)
                 THEN 1 ELSE 0 END), 0)
             FROM tweets t
             WHERE t.archived_at IS NOT NULL AND t.archive_directory IS NOT NULL",
            [],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )?;
        stats.total_tweets = total_tweets.max(0) as u64;
        stats.purged_tweets = purged_tweets.max(0) as u64;
        stats.sent_unpurged_tweets = sent_unpurged.max(0) as u64;
        stats.pending_tweets = pending_tweets.max(0) as u64;
        stats.unsent_tweets = unsent_tweets.max(0) as u64;

        let (file_count, total_bytes): (i64, i64) = self.connection.query_row(
            "SELECT COUNT(*), COALESCE(SUM(CASE WHEN m.size_bytes > 0 THEN m.size_bytes ELSE 0 END), 0)
             FROM media m
             JOIN tweets t ON t.id = m.tweet_id
             WHERE t.archived_at IS NOT NULL AND t.local_media_purged_at IS NULL",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        stats.archived_media_files = file_count.max(0) as u64;
        stats.total_bytes = total_bytes.max(0) as u64;

        let (independent_bytes, grouped_bytes, dedup_saved_files): (i64, i64, i64) =
            self.connection.query_row(
                "SELECT
                     COALESCE(SUM(CASE WHEN m.content_link_group IS NULL AND m.size_bytes > 0 THEN m.size_bytes ELSE 0 END), 0),
                     COALESCE((
                         SELECT SUM(group_bytes) FROM (
                             SELECT MAX(CASE WHEN m2.size_bytes > 0 THEN m2.size_bytes ELSE 0 END) AS group_bytes
                             FROM media m2
                             JOIN tweets t2 ON t2.id = m2.tweet_id
                             WHERE t2.archived_at IS NOT NULL
                               AND t2.local_media_purged_at IS NULL
                               AND m2.content_link_group IS NOT NULL
                             GROUP BY m2.content_link_group
                         )
                     ), 0),
                     COALESCE((
                         SELECT SUM(CASE WHEN group_count > 1 THEN group_count - 1 ELSE 0 END) FROM (
                             SELECT COUNT(*) AS group_count
                             FROM media m2
                             JOIN tweets t2 ON t2.id = m2.tweet_id
                             WHERE t2.archived_at IS NOT NULL
                               AND t2.local_media_purged_at IS NULL
                               AND m2.content_link_group IS NOT NULL
                             GROUP BY m2.content_link_group
                         )
                     ), 0)
                 FROM media m
                 JOIN tweets t ON t.id = m.tweet_id
                 WHERE t.archived_at IS NOT NULL AND t.local_media_purged_at IS NULL",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )?;
        stats.deduplicated_bytes = independent_bytes.max(0) as u64 + grouped_bytes.max(0) as u64;
        stats.dedup_saved_bytes = stats.total_bytes.saturating_sub(stats.deduplicated_bytes);
        stats.deduplicated_media_files = dedup_saved_files.max(0) as u64;

        let mut stmt = self.connection.prepare(
            "SELECT
                 un.username,
                 un.display_name,
                 COUNT(DISTINCT t.id) AS tweet_count,
                 COALESCE(SUM(CASE WHEN t.local_media_purged_at IS NULL THEN 1 ELSE 0 END), 0) AS unpurged_media_rows,
                 COALESCE(SUM(CASE WHEN t.local_media_purged_at IS NULL AND m.size_bytes > 0 THEN m.size_bytes ELSE 0 END), 0) AS total_bytes,
                 COUNT(DISTINCT CASE WHEN t.local_media_purged_at IS NOT NULL THEN t.id END) AS purged_tweet_count
             FROM tweets t
             LEFT JOIN user_names un ON un.id = (SELECT id FROM user_names WHERE user_id = t.user_id ORDER BY id DESC LIMIT 1)
             LEFT JOIN media m ON m.tweet_id = t.id
             WHERE t.archived_at IS NOT NULL AND t.archive_directory IS NOT NULL
             GROUP BY un.username, un.display_name
             ORDER BY total_bytes DESC, tweet_count DESC
             LIMIT 50",
        )?;
        stats.by_author = stmt
            .query_map([], |row| {
                Ok(AuthorStorageStat {
                    username: row.get(0)?,
                    display_name: row.get(1)?,
                    tweet_count: row.get::<_, i64>(2)?.max(0) as u64,
                    file_count: row.get::<_, i64>(3)?.max(0) as u64,
                    total_bytes: row.get::<_, i64>(4)?.max(0) as u64,
                    purged_tweet_count: row.get::<_, i64>(5)?.max(0) as u64,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(stats)
    }

    /// List archived tweets that are durably confirmed delivered to Telegram,
    /// have no in-flight/retrying/failed/unknown outbox items, are not unverified
    /// legacy records, have not been purged yet, and whose confirmation timestamp
    /// is at or before `cutoff_iso`.
    pub fn list_purgeable_confirmed_tweets(
        &self,
        cutoff_iso: &str,
    ) -> Result<Vec<PurgeCandidateTweet>, StorageError> {
        let mut stmt = self.connection.prepare(
            "SELECT t.id, t.tweet_id, t.archive_directory,
                    COALESCE(
                        (SELECT MAX(d.sent_at) FROM tg_deliveries d
                         WHERE d.tweet_id = t.tweet_id AND d.delivery_state = 'active' AND d.message_id > 0),
                        (SELECT MAX(o.updated_at) FROM telegram_outbox o
                         WHERE o.tweet_id = t.id AND o.state = 'SENT' AND o.telegram_message_id IS NOT NULL AND o.telegram_message_id != '')
                    ) AS confirmed_at
             FROM tweets t
             WHERE t.archived_at IS NOT NULL
               AND t.archive_directory IS NOT NULL
               AND t.local_media_purged_at IS NULL
               AND NOT EXISTS (
                   SELECT 1 FROM telegram_outbox o
                   WHERE o.tweet_id = t.id
                     AND o.state IN ('QUEUED', 'IN_FLIGHT', 'RETRY_WAIT', 'UNKNOWN', 'FAILED_PERMANENT')
               )
               AND (
                   (
                       EXISTS (
                           SELECT 1 FROM tg_deliveries d
                           WHERE d.tweet_id = t.tweet_id AND d.delivery_state = 'active' AND d.message_id > 0
                       )
                       AND (
                           COALESCE(t.expected_media_count, 0) <= 0
                           OR (
                               SELECT COUNT(DISTINCT d.media_asset_id) FROM tg_deliveries d
                               WHERE d.tweet_id = t.tweet_id
                                 AND d.delivery_state = 'active'
                                 AND d.media_asset_id IS NOT NULL
                           ) >= t.expected_media_count
                       )
                   )
                   OR (
                       COALESCE(t.legacy_unverified_tg, 0) = 0
                       AND EXISTS (
                           SELECT 1 FROM telegram_outbox o
                           WHERE o.tweet_id = t.id AND o.state != 'CANCELLED'
                       )
                       AND NOT EXISTS (
                           SELECT 1 FROM telegram_outbox o
                           WHERE o.tweet_id = t.id
                             AND o.state != 'CANCELLED'
                             AND NOT (o.state = 'SENT' AND o.telegram_message_id IS NOT NULL AND o.telegram_message_id != '')
                       )
                   )
               )
             ORDER BY t.id ASC",
        )?;
        let raw = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut media_stmt = self.connection.prepare(
            "SELECT relative_path, content_link_group FROM media WHERE tweet_id = ?1 ORDER BY media_index ASC",
        )?;
        let mut results = Vec::new();
        for (tweet_row_id, tweet_id, archive_directory, confirmed_at) in raw {
            let Some(confirmed_at) = confirmed_at.filter(|ts| !ts.trim().is_empty()) else {
                continue;
            };
            if confirmed_at.as_str() > cutoff_iso {
                continue;
            }
            let media_items = media_stmt
                .query_map([tweet_row_id], |row| {
                    Ok(PurgeCandidateMediaItem {
                        relative_path: row.get::<_, String>(0)?,
                        content_link_group: row.get::<_, Option<String>>(1)?,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
            let media_relative_paths = media_items
                .iter()
                .map(|item| item.relative_path.clone())
                .collect();
            results.push(PurgeCandidateTweet {
                tweet_row_id,
                tweet_id,
                archive_directory,
                confirmed_at,
                media_relative_paths,
                media_items,
            });
        }
        Ok(results)
    }

    /// Count unpurged media references across the entire archive library for
    /// each supplied `content_link_group`.
    pub fn count_unpurged_refs_by_link_group(
        &self,
        groups: &[String],
    ) -> Result<std::collections::HashMap<String, u64>, StorageError> {
        let mut counts = std::collections::HashMap::new();
        if groups.is_empty() {
            return Ok(counts);
        }
        for chunk in groups.chunks(500) {
            let placeholders = (1..=chunk.len())
                .map(|idx| format!("?{idx}"))
                .collect::<Vec<_>>()
                .join(", ");
            let sql = format!(
                "SELECT m.content_link_group, COUNT(*)
                 FROM media m
                 JOIN tweets t ON t.id = m.tweet_id
                 WHERE t.archived_at IS NOT NULL
                   AND t.local_media_purged_at IS NULL
                   AND m.content_link_group IN ({placeholders})
                 GROUP BY m.content_link_group"
            );
            let mut stmt = self.connection.prepare(&sql)?;
            let params: Vec<Value> = chunk.iter().cloned().map(Value::Text).collect();
            let rows = stmt.query_map(params_from_iter(params), |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?.max(0) as u64,
                ))
            })?;
            for row in rows {
                let (group, count) = row?;
                counts.insert(group, count);
            }
        }
        Ok(counts)
    }

    pub fn mark_tweet_local_media_purged(
        &self,
        tweet_row_id: i64,
        purged_at: &str,
    ) -> Result<bool, StorageError> {
        let updated = self.connection.execute(
            "UPDATE tweets SET local_media_purged_at = ?1 WHERE id = ?2",
            rusqlite::params![purged_at, tweet_row_id],
        )?;
        Ok(updated > 0)
    }

    pub fn all_outbox_entries_confirmed_for_tweet(
        &self,
        bot_identity: &str,
        chat_id: &str,
        tweet_row_id: i64,
    ) -> Result<bool, StorageError> {
        let (total, confirmed): (i64, i64) = self.connection.query_row(
            "SELECT COUNT(*), COALESCE(SUM(CASE WHEN state = 'SENT' AND telegram_message_id IS NOT NULL AND telegram_message_id != '' THEN 1 ELSE 0 END), 0)
             FROM telegram_outbox
             WHERE bot_identity = ?1 AND chat_id = ?2 AND tweet_id = ?3 AND state != 'CANCELLED'",
            rusqlite::params![bot_identity, chat_id, tweet_row_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        Ok(total > 0 && total == confirmed)
    }

    pub fn list_media_paths_for_tweet_row(
        &self,
        tweet_row_id: i64,
    ) -> Result<(Option<String>, Vec<String>), StorageError> {
        use rusqlite::OptionalExtension;
        let archive_dir: Option<String> = self
            .connection
            .query_row(
                "SELECT archive_directory FROM tweets WHERE id = ?1",
                [tweet_row_id],
                |row| row.get(0),
            )
            .optional()?
            .flatten();
        let mut stmt = self.connection.prepare(
            "SELECT relative_path FROM media WHERE tweet_id = ?1 ORDER BY media_index ASC",
        )?;
        let paths = stmt
            .query_map([tweet_row_id], |row| row.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok((archive_dir, paths))
    }

    pub fn list_unsent_archived_tweet_ids(
        &self,
        bot_identity: Option<&str>,
        chat_id: Option<&str>,
        limit: u32,
    ) -> Result<Vec<String>, StorageError> {
        let mut scope_sql = String::new();
        let mut params: Vec<Value> = Vec::new();
        if let Some(bot) = bot_identity.map(str::trim).filter(|v| !v.is_empty()) {
            scope_sql.push_str(" AND o.bot_identity = ?");
            params.push(Value::Text(bot.to_owned()));
        }
        let mut delivery_scope_sql = String::new();
        let mut delivery_params: Vec<Value> = Vec::new();
        if let Some(chat) = chat_id.map(str::trim).filter(|v| !v.is_empty()) {
            scope_sql.push_str(" AND o.chat_id = ?");
            params.push(Value::Text(chat.to_owned()));
            delivery_scope_sql.push_str(" AND d.chat_id = ?");
            delivery_params.push(Value::Text(chat.to_owned()));
        }
        params.extend(delivery_params);
        params.push(Value::Integer(i64::from(limit.clamp(1, 500))));
        let sql = format!(
            "SELECT t.tweet_id FROM tweets t
             WHERE t.archived_at IS NOT NULL
               AND t.archive_directory IS NOT NULL
               AND NOT EXISTS (SELECT 1 FROM telegram_outbox o WHERE o.tweet_id = t.id{scope_sql} AND o.state IN ('SENT', 'QUEUED', 'IN_FLIGHT', 'RETRY_WAIT'))
               AND NOT EXISTS (SELECT 1 FROM tg_deliveries d WHERE d.tweet_id = t.tweet_id{delivery_scope_sql} AND d.delivery_state = 'active')
             ORDER BY t.archived_at DESC, t.id DESC
             LIMIT ?"
        );
        let mut stmt = self.connection.prepare(&sql)?;
        let ids = stmt
            .query_map(params_from_iter(params.iter()), |row| {
                row.get::<_, String>(0)
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(ids)
    }

    /// Delete the specified archived tweets from SQLite along with dependent
    /// ledger/reconcile rows (`tg_deliveries`, `media_assets`, `reconcile_issues`)
    /// and cascaded child rows (`jobs`, `media`, `tweet_tags`, `tweets_fts`, etc.).
    pub fn delete_archived_tweets(
        &self,
        tweet_ids: &[String],
    ) -> Result<Vec<DeletedArchivedTweet>, StorageError> {
        let mut unique_ids = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for raw in tweet_ids {
            let trimmed = raw.trim();
            if !trimmed.is_empty() && seen.insert(trimmed.to_owned()) {
                unique_ids.push(trimmed.to_owned());
            }
        }
        if unique_ids.is_empty() {
            return Ok(Vec::new());
        }

        let tx = self.connection.unchecked_transaction()?;
        let mut deleted = Vec::with_capacity(unique_ids.len());
        for tweet_id in &unique_ids {
            let found: Option<(i64, Option<String>)> = tx
                .query_row(
                    "SELECT id, archive_directory FROM tweets WHERE tweet_id = ?1",
                    [tweet_id],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()?;
            let Some((row_id, archive_directory)) = found else {
                continue;
            };
            tx.execute("DELETE FROM tg_deliveries WHERE tweet_id = ?1", [tweet_id])?;
            tx.execute("DELETE FROM media_assets WHERE tweet_id = ?1", [tweet_id])?;
            tx.execute(
                "DELETE FROM reconcile_issues WHERE tweet_id = ?1",
                [tweet_id],
            )?;
            tx.execute("DELETE FROM tweets WHERE id = ?1", [row_id])?;
            deleted.push(DeletedArchivedTweet {
                tweet_id: tweet_id.clone(),
                archive_directory,
            });
        }
        tx.commit()?;
        Ok(deleted)
    }
}
