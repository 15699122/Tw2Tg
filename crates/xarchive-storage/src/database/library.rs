use rusqlite::{params_from_iter, types::Value};
use serde::{Deserialize, Serialize};

use crate::{Database, StorageError};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TelegramLibraryFilter {
    Unsent,
    Sent,
    FailedOrUnknown,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArchivedLibraryFilter {
    pub query: Option<String>,
    pub username: Option<String>,
    pub tag: Option<String>,
    /// Exact tag names; a tweet must carry every listed tag (multi-select filter).
    #[serde(default)]
    pub tags: Vec<String>,
    pub media_kind: Option<String>,
    pub since: Option<String>,
    pub until: Option<String>,
    #[serde(default)]
    pub telegram_status: Option<TelegramLibraryFilter>,
    #[serde(default)]
    pub telegram_bot_identity: Option<String>,
    #[serde(default)]
    pub telegram_chat_id: Option<String>,
    pub limit: u32,
    pub offset: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArchivedLibraryCard {
    pub tweet_id: String,
    pub username: Option<String>,
    pub display_name: Option<String>,
    pub text: Option<String>,
    pub created_at: Option<String>,
    pub archived_at: String,
    pub archive_directory: String,
    pub media_count: u64,
    pub media_kinds: Vec<String>,
    pub preview_relative_path: Option<String>,
    pub tags: Vec<String>,
    #[serde(default)]
    pub telegram_delivery_state: Option<String>,
    #[serde(default)]
    pub telegram_message_id: Option<String>,
    #[serde(default)]
    pub telegram_chat_id: Option<String>,
    #[serde(default)]
    pub local_media_purged_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArchivedLibraryMediaItem {
    pub media_index: i64,
    pub media_type: String,
    pub relative_path: String,
    pub sha256: Option<String>,
    pub file_size: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArchivedLibraryDetail {
    #[serde(flatten)]
    pub card: ArchivedLibraryCard,
    pub media: Vec<ArchivedLibraryMediaItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArchivedLibraryPage {
    pub items: Vec<ArchivedLibraryCard>,
    pub total: u64,
    pub limit: u32,
    pub offset: u32,
    #[serde(default)]
    pub telegram_unsent_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArchivedQuotedRef {
    pub tweet_id: String,
    /// `None` when the quoted tweet itself has not been archived locally.
    pub detail: Option<ArchivedLibraryDetail>,
}

/// Reply-chain and quote relations of one archived tweet.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArchivedTweetContext {
    /// Archived ancestors, oldest first (the immediate parent is last).
    pub ancestors: Vec<ArchivedLibraryDetail>,
    /// First missing (not archived) ancestor id, when the chain breaks.
    pub missing_ancestor_id: Option<String>,
    /// Archived descendants in chronological order (nested replies included).
    pub replies: Vec<ArchivedLibraryDetail>,
    pub quoted: Option<ArchivedQuotedRef>,
}

const CONTEXT_MAX_ANCESTORS: usize = 25;
const CONTEXT_MAX_REPLIES: usize = 50;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct KnownBatchAccount {
    pub username: String,
    pub profile_url: String,
    pub last_batch_at: String,
    pub last_archived_at: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct AuthorStorageStat {
    pub username: Option<String>,
    pub display_name: Option<String>,
    pub tweet_count: u64,
    pub file_count: u64,
    pub total_bytes: u64,
    pub purged_tweet_count: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct LibraryStorageStats {
    pub total_tweets: u64,
    pub archived_media_files: u64,
    pub total_bytes: u64,
    #[serde(default)]
    pub deduplicated_bytes: u64,
    #[serde(default)]
    pub dedup_saved_bytes: u64,
    #[serde(default)]
    pub deduplicated_media_files: u64,
    pub purged_tweets: u64,
    pub sent_unpurged_tweets: u64,
    pub pending_tweets: u64,
    pub unsent_tweets: u64,
    pub by_author: Vec<AuthorStorageStat>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurgeCandidateMediaItem {
    pub relative_path: String,
    pub content_link_group: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurgeCandidateTweet {
    pub tweet_row_id: i64,
    pub tweet_id: String,
    pub archive_directory: String,
    pub confirmed_at: String,
    pub media_relative_paths: Vec<String>,
    pub media_items: Vec<PurgeCandidateMediaItem>,
}

/// Build an FTS5 `trigram` MATCH expression when every whitespace-delimited term
/// has at least 3 Unicode scalar values. Shorter terms return `None` so callers
/// fall back to escaped `LIKE` matching (preserving 1-2 char CJK/English queries).
fn build_fts5_match_query(raw: &str) -> Option<String> {
    let mut terms = Vec::new();
    for token in raw.split_whitespace() {
        let cleaned: String = token.chars().filter(|ch| !ch.is_control()).collect();
        if cleaned.is_empty() {
            continue;
        }
        if cleaned.chars().count() < 3 {
            return None;
        }
        let escaped = cleaned.replace('"', "\"\"");
        terms.push(format!("\"{escaped}\""));
    }
    if terms.is_empty() {
        None
    } else {
        Some(terms.join(" "))
    }
}

fn escape_like_pattern(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 2);
    out.push('%');
    for ch in raw.to_lowercase().chars() {
        if matches!(ch, '\\' | '%' | '_') {
            out.push('\\');
        }
        out.push(ch);
    }
    out.push('%');
    out
}

impl Database {
    /// Rebuild the `tweets_fts` virtual table from canonical archive tables.
    pub fn rebuild_tweets_fts(&self) -> Result<(), StorageError> {
        let tx = self.connection.unchecked_transaction()?;
        tx.execute_batch(
            "DELETE FROM tweets_fts;
             INSERT INTO tweets_fts(rowid, tweet_id, text, username, display_name, tags_text, quote_reply_text)
             SELECT
                 t.id,
                 t.tweet_id,
                 COALESCE(t.text, ''),
                 COALESCE((SELECT un.username FROM user_names un WHERE un.user_id = t.user_id ORDER BY un.id DESC LIMIT 1), ''),
                 COALESCE((SELECT un.display_name FROM user_names un WHERE un.user_id = t.user_id ORDER BY un.id DESC LIMIT 1), ''),
                 COALESCE((SELECT GROUP_CONCAT(tg.name, ' ') FROM tweet_tags tt JOIN tags tg ON tg.id = tt.tag_id WHERE tt.tweet_id = t.id), ''),
                 TRIM(
                     COALESCE(t.reply_to_tweet_id, '') || ' ' ||
                     COALESCE((SELECT rt.text FROM tweets rt WHERE rt.tweet_id = t.reply_to_tweet_id LIMIT 1), '') || ' ' ||
                     COALESCE(t.quoted_tweet_id, '') || ' ' ||
                     COALESCE((SELECT qt.text FROM tweets qt WHERE qt.tweet_id = t.quoted_tweet_id LIMIT 1), '')
                 )
             FROM tweets t
             WHERE t.archived_at IS NOT NULL;",
        )?;
        tx.commit()?;
        Ok(())
    }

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
    /// Query locally archived tweets with optional text/author/media-kind filters and pagination.
    pub fn query_archived_library(
        &self,
        filter: &ArchivedLibraryFilter,
    ) -> Result<ArchivedLibraryPage, StorageError> {
        let limit = filter.limit.clamp(1, 100);
        let offset = filter.offset;

        let mut where_clauses = vec![
            "t.archived_at IS NOT NULL".to_owned(),
            "t.archive_directory IS NOT NULL".to_owned(),
        ];
        let mut bind_values: Vec<Value> = Vec::new();

        if let Some(username) = filter
            .username
            .as_deref()
            .map(|value| value.trim().trim_start_matches('@'))
            .filter(|value| !value.is_empty())
        {
            let pattern = format!("%{}%", username.to_lowercase());
            where_clauses.push(
                "(LOWER(COALESCE(un.username, '')) LIKE ? OR LOWER(COALESCE(un.display_name, '')) LIKE ?)"
                    .to_owned(),
            );
            bind_values.push(Value::Text(pattern.clone()));
            bind_values.push(Value::Text(pattern));
        }

        if let Some(query) = filter
            .query
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            if let Some(fts_expr) = build_fts5_match_query(query) {
                where_clauses.push(
                    "EXISTS (SELECT 1 FROM tweets_fts WHERE rowid = t.id AND tweets_fts MATCH ?)"
                        .to_owned(),
                );
                bind_values.push(Value::Text(fts_expr));
            } else {
                let pattern = escape_like_pattern(query);
                where_clauses.push(
                    "(LOWER(COALESCE(t.text, '')) LIKE ? ESCAPE '\\' OR LOWER(COALESCE(un.username, '')) LIKE ? ESCAPE '\\' OR LOWER(COALESCE(un.display_name, '')) LIKE ? ESCAPE '\\' OR LOWER(t.tweet_id) LIKE ? ESCAPE '\\' OR LOWER(COALESCE(t.reply_to_tweet_id, '')) LIKE ? ESCAPE '\\' OR LOWER(COALESCE(t.quoted_tweet_id, '')) LIKE ? ESCAPE '\\' OR EXISTS (SELECT 1 FROM tweet_tags tt JOIN tags tg ON tg.id = tt.tag_id WHERE tt.tweet_id = t.id AND LOWER(tg.name) LIKE ? ESCAPE '\\'))"
                        .to_owned(),
                );
                for _ in 0..7 {
                    bind_values.push(Value::Text(pattern.clone()));
                }
            }
        }

        if let Some(tag) = filter
            .tag
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            let pattern = format!("%{}%", tag.to_lowercase());
            where_clauses.push(
                "EXISTS (SELECT 1 FROM tweet_tags tt JOIN tags tg ON tg.id = tt.tag_id WHERE tt.tweet_id = t.id AND LOWER(tg.name) LIKE ?)"
                    .to_owned(),
            );
            bind_values.push(Value::Text(pattern));
        }

        for tag in filter
            .tags
            .iter()
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
        {
            where_clauses.push(
                "EXISTS (SELECT 1 FROM tweet_tags tt JOIN tags tg ON tg.id = tt.tag_id WHERE tt.tweet_id = t.id AND tg.name = ?)"
                    .to_owned(),
            );
            bind_values.push(Value::Text(tag.to_owned()));
        }

        if let Some(since) = filter
            .since
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            where_clauses.push("t.archived_at >= ?".to_owned());
            bind_values.push(Value::Text(since.to_owned()));
        }

        if let Some(until) = filter
            .until
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            let bound = if until.len() == 10 {
                format!("{until}T23:59:59.999Z")
            } else {
                until.to_owned()
            };
            where_clauses.push("t.archived_at <= ?".to_owned());
            bind_values.push(Value::Text(bound));
        }

        if let Some(media_kind) = filter
            .media_kind
            .as_deref()
            .map(|value| value.trim().to_ascii_lowercase())
            .filter(|value| !value.is_empty() && value != "all")
        {
            match media_kind.as_str() {
                "image" | "photo" => {
                    where_clauses.push(
                        "EXISTS (SELECT 1 FROM media m WHERE m.tweet_id = t.id AND LOWER(m.media_type) IN ('photo', 'image'))"
                            .to_owned(),
                    );
                }
                "video" => {
                    where_clauses.push(
                        "EXISTS (SELECT 1 FROM media m WHERE m.tweet_id = t.id AND LOWER(m.media_type) IN ('video', 'animated_gif', 'gif'))"
                            .to_owned(),
                    );
                }
                _ => {}
            }
        }

        let bot_scope = filter
            .telegram_bot_identity
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let chat_scope = filter
            .telegram_chat_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());

        let mut scope_sql = String::new();
        let mut scope_values: Vec<Value> = Vec::new();
        if let Some(bot) = bot_scope {
            scope_sql.push_str(" AND o.bot_identity = ?");
            scope_values.push(Value::Text(bot.to_owned()));
        }
        if let Some(chat) = chat_scope {
            scope_sql.push_str(" AND o.chat_id = ?");
            scope_values.push(Value::Text(chat.to_owned()));
        }

        let mut delivery_scope_sql = String::new();
        let mut delivery_scope_values: Vec<Value> = Vec::new();
        if let Some(chat) = chat_scope {
            delivery_scope_sql.push_str(" AND d.chat_id = ?");
            delivery_scope_values.push(Value::Text(chat.to_owned()));
        }

        if let Some(tg_status) = filter.telegram_status {
            match tg_status {
                TelegramLibraryFilter::Unsent => {
                    where_clauses.push(format!(
                        "NOT EXISTS (SELECT 1 FROM telegram_outbox o WHERE o.tweet_id = t.id{scope_sql} AND o.state IN ('SENT', 'QUEUED', 'IN_FLIGHT', 'RETRY_WAIT')) AND NOT EXISTS (SELECT 1 FROM tg_deliveries d WHERE d.tweet_id = t.tweet_id{delivery_scope_sql} AND d.delivery_state = 'active')"
                    ));
                    bind_values.extend(scope_values.iter().cloned());
                    bind_values.extend(delivery_scope_values.iter().cloned());
                }
                TelegramLibraryFilter::Sent => {
                    where_clauses.push(format!(
                        "(EXISTS (SELECT 1 FROM telegram_outbox o WHERE o.tweet_id = t.id{scope_sql} AND o.state = 'SENT') OR EXISTS (SELECT 1 FROM tg_deliveries d WHERE d.tweet_id = t.tweet_id{delivery_scope_sql} AND d.delivery_state = 'active'))"
                    ));
                    bind_values.extend(scope_values.iter().cloned());
                    bind_values.extend(delivery_scope_values.iter().cloned());
                }
                TelegramLibraryFilter::FailedOrUnknown => {
                    where_clauses.push(format!(
                        "EXISTS (SELECT 1 FROM telegram_outbox o WHERE o.tweet_id = t.id{scope_sql} AND o.state IN ('FAILED_PERMANENT', 'UNKNOWN'))"
                    ));
                    bind_values.extend(scope_values.iter().cloned());
                }
            }
        }

        let unsent_count_sql = format!(
            "SELECT COUNT(*) FROM tweets t
             WHERE t.archived_at IS NOT NULL
               AND t.archive_directory IS NOT NULL
               AND NOT EXISTS (SELECT 1 FROM telegram_outbox o WHERE o.tweet_id = t.id{scope_sql} AND o.state IN ('SENT', 'QUEUED', 'IN_FLIGHT', 'RETRY_WAIT'))
               AND NOT EXISTS (SELECT 1 FROM tg_deliveries d WHERE d.tweet_id = t.tweet_id{delivery_scope_sql} AND d.delivery_state = 'active')"
        );
        let mut unsent_count_values = scope_values.clone();
        unsent_count_values.extend(delivery_scope_values.iter().cloned());
        let unsent_i64: i64 = self.connection.query_row(
            &unsent_count_sql,
            params_from_iter(unsent_count_values.iter()),
            |row| row.get(0),
        )?;
        let telegram_unsent_count = u64::try_from(unsent_i64).unwrap_or(0);

        let where_sql = where_clauses.join(" AND ");
        let join_sql = "LEFT JOIN user_names un ON un.id = (SELECT id FROM user_names WHERE user_id = t.user_id ORDER BY id DESC LIMIT 1)";
        let count_sql = format!("SELECT COUNT(*) FROM tweets t {join_sql} WHERE {where_sql}");
        let total_i64: i64 =
            self.connection
                .query_row(&count_sql, params_from_iter(bind_values.iter()), |row| {
                    row.get(0)
                })?;
        let total = u64::try_from(total_i64).unwrap_or(0);

        let select_sql = format!(
            "SELECT t.id, t.tweet_id, un.username, un.display_name, t.text, t.created_at, t.archived_at, t.archive_directory, t.local_media_purged_at
             FROM tweets t
             {join_sql}
             WHERE {where_sql}
             ORDER BY t.archived_at DESC, t.id DESC
             LIMIT ? OFFSET ?"
        );
        let mut page_values = bind_values;
        page_values.push(Value::Integer(i64::from(limit)));
        page_values.push(Value::Integer(i64::from(offset)));

        let mut stmt = self.connection.prepare(&select_sql)?;
        let rows = stmt
            .query_map(params_from_iter(page_values.iter()), |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, Option<String>>(4)?,
                    row.get::<_, Option<String>>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, String>(7)?,
                    row.get::<_, Option<String>>(8)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut items = Vec::with_capacity(rows.len());
        let mut media_stmt = self.connection.prepare(
            "SELECT media_type, relative_path FROM media WHERE tweet_id = ?1 ORDER BY media_index ASC",
        )?;
        let mut tags_stmt = self.connection.prepare(
            "SELECT tg.name FROM tweet_tags tt JOIN tags tg ON tg.id = tt.tag_id WHERE tt.tweet_id = ?1 ORDER BY tg.name ASC",
        )?;
        let outbox_state_sql = format!(
            "SELECT o.state, o.telegram_message_id, o.chat_id
             FROM telegram_outbox o
             WHERE o.tweet_id = ?{scope_sql}
             ORDER BY CASE o.state
                 WHEN 'SENT' THEN 1
                 WHEN 'IN_FLIGHT' THEN 2
                 WHEN 'QUEUED' THEN 3
                 WHEN 'RETRY_WAIT' THEN 4
                 WHEN 'UNKNOWN' THEN 5
                 WHEN 'FAILED_PERMANENT' THEN 6
                 ELSE 7
               END ASC, o.id DESC
             LIMIT 1"
        );
        let mut outbox_stmt = self.connection.prepare(&outbox_state_sql)?;

        for (
            tweet_row_id,
            tweet_id,
            username,
            display_name,
            text,
            created_at,
            archived_at,
            archive_directory,
            local_media_purged_at,
        ) in rows
        {
            let media_rows = media_stmt
                .query_map([tweet_row_id], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                })?
                .collect::<Result<Vec<_>, _>>()?;
            let tags = tags_stmt
                .query_map([tweet_row_id], |row| row.get::<_, String>(0))?
                .collect::<Result<Vec<_>, _>>()?;
            let mut outbox_params = Vec::with_capacity(1 + scope_values.len());
            outbox_params.push(Value::Integer(tweet_row_id));
            outbox_params.extend(scope_values.iter().cloned());
            let outbox_info: Option<(String, Option<String>, String)> = {
                use rusqlite::OptionalExtension;
                outbox_stmt
                    .query_row(params_from_iter(outbox_params.iter()), |row| {
                        Ok((
                            row.get::<_, String>(0)?,
                            row.get::<_, Option<String>>(1)?,
                            row.get::<_, String>(2)?,
                        ))
                    })
                    .optional()?
            };
            let ledger_delivery_info: Option<(String, String)> = {
                use rusqlite::OptionalExtension;
                let mut ledger_params = vec![Value::Text(tweet_id.clone())];
                ledger_params.extend(delivery_scope_values.iter().cloned());
                let ledger_sql = format!(
                    "SELECT CAST(d.message_id AS TEXT), d.chat_id
                     FROM tg_deliveries d
                     WHERE d.tweet_id = ?{delivery_scope_sql}
                       AND d.delivery_state = 'active'
                     ORDER BY d.is_caption_carrier DESC, d.message_id ASC
                     LIMIT 1"
                );
                self.connection
                    .query_row(&ledger_sql, params_from_iter(ledger_params.iter()), |row| {
                        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                    })
                    .optional()?
            };
            let (telegram_delivery_state, telegram_message_id, telegram_chat_id) = match outbox_info
            {
                Some((state, msg_id, chat_id)) if state == "SENT" => {
                    let resolved_msg_id =
                        msg_id.or_else(|| ledger_delivery_info.as_ref().map(|(id, _)| id.clone()));
                    (Some("sent".to_owned()), resolved_msg_id, Some(chat_id))
                }
                other => {
                    if let Some((msg_id, chat_id)) = ledger_delivery_info {
                        (Some("sent".to_owned()), Some(msg_id), Some(chat_id))
                    } else if let Some((state, msg_id, chat_id)) = other {
                        let normalized = match state.as_str() {
                            "SENT" => "sent",
                            "QUEUED" | "IN_FLIGHT" | "RETRY_WAIT" => "pending",
                            "FAILED_PERMANENT" | "UNKNOWN" => "failed_or_unknown",
                            _ => "unsent",
                        };
                        (Some(normalized.to_owned()), msg_id, Some(chat_id))
                    } else {
                        (Some("unsent".to_owned()), None, None)
                    }
                }
            };
            let media_count = media_rows.len() as u64;
            let mut media_kinds: Vec<String> = Vec::new();
            let mut preview_relative_path: Option<String> = None;
            for (kind, rel_path) in &media_rows {
                if !media_kinds.iter().any(|existing| existing == kind) {
                    media_kinds.push(kind.clone());
                }
                if preview_relative_path.is_none()
                    && (kind.eq_ignore_ascii_case("photo") || kind.eq_ignore_ascii_case("image"))
                {
                    preview_relative_path = Some(rel_path.clone());
                }
            }
            if preview_relative_path.is_none() {
                preview_relative_path = media_rows.first().map(|(_, path)| path.clone());
            }
            items.push(ArchivedLibraryCard {
                tweet_id,
                username,
                display_name,
                text,
                created_at,
                archived_at,
                archive_directory,
                media_count,
                media_kinds,
                preview_relative_path,
                tags,
                telegram_delivery_state,
                telegram_message_id,
                telegram_chat_id,
                local_media_purged_at,
            });
        }

        Ok(ArchivedLibraryPage {
            items,
            total,
            limit,
            offset,
            telegram_unsent_count,
        })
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

    /// Fetch full archived tweet metadata, tags, and ordered media list by `tweet_id`.
    pub fn get_archived_tweet_detail(
        &self,
        tweet_id: &str,
    ) -> Result<Option<ArchivedLibraryDetail>, StorageError> {
        use rusqlite::OptionalExtension;
        let row = self
            .connection
            .query_row(
                "SELECT t.id, t.tweet_id, un.username, un.display_name, t.text, t.created_at, t.archived_at, t.archive_directory, t.local_media_purged_at
                 FROM tweets t
                 LEFT JOIN user_names un ON un.id = (SELECT id FROM user_names WHERE user_id = t.user_id ORDER BY id DESC LIMIT 1)
                 WHERE t.tweet_id = ?1
                   AND t.archived_at IS NOT NULL
                   AND t.archive_directory IS NOT NULL",
                [tweet_id],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, Option<String>>(2)?,
                        row.get::<_, Option<String>>(3)?,
                        row.get::<_, Option<String>>(4)?,
                        row.get::<_, Option<String>>(5)?,
                        row.get::<_, String>(6)?,
                        row.get::<_, String>(7)?,
                        row.get::<_, Option<String>>(8)?,
                    ))
                },
            )
            .optional()?;
        let Some((
            tweet_row_id,
            tweet_id,
            username,
            display_name,
            text,
            created_at,
            archived_at,
            archive_directory,
            local_media_purged_at,
        )) = row
        else {
            return Ok(None);
        };

        let mut media_stmt = self.connection.prepare(
            "SELECT media_index, media_type, relative_path, sha256, size_bytes
             FROM media
             WHERE tweet_id = ?1
             ORDER BY media_index ASC",
        )?;
        let media = media_stmt
            .query_map([tweet_row_id], |row| {
                Ok(ArchivedLibraryMediaItem {
                    media_index: row.get(0)?,
                    media_type: row.get(1)?,
                    relative_path: row.get(2)?,
                    sha256: row.get(3)?,
                    file_size: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut tags_stmt = self.connection.prepare(
            "SELECT tg.name FROM tweet_tags tt JOIN tags tg ON tg.id = tt.tag_id WHERE tt.tweet_id = ?1 ORDER BY tg.name ASC",
        )?;
        let tags = tags_stmt
            .query_map([tweet_row_id], |row| row.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;

        let media_count = media.len() as u64;
        let mut media_kinds: Vec<String> = Vec::new();
        let mut preview_relative_path: Option<String> = None;
        for item in &media {
            if !media_kinds
                .iter()
                .any(|existing| existing == &item.media_type)
            {
                media_kinds.push(item.media_type.clone());
            }
            if preview_relative_path.is_none()
                && (item.media_type.eq_ignore_ascii_case("photo")
                    || item.media_type.eq_ignore_ascii_case("image"))
            {
                preview_relative_path = Some(item.relative_path.clone());
            }
        }
        if preview_relative_path.is_none() {
            preview_relative_path = media.first().map(|item| item.relative_path.clone());
        }

        let outbox_info: Option<(String, Option<String>, String)> = self
            .connection
            .query_row(
                "SELECT o.state, o.telegram_message_id, o.chat_id
                 FROM telegram_outbox o
                 WHERE o.tweet_id = ?1
                 ORDER BY CASE o.state
                     WHEN 'SENT' THEN 1
                     WHEN 'IN_FLIGHT' THEN 2
                     WHEN 'QUEUED' THEN 3
                     WHEN 'RETRY_WAIT' THEN 4
                     WHEN 'UNKNOWN' THEN 5
                     WHEN 'FAILED_PERMANENT' THEN 6
                     ELSE 7
                   END ASC, o.id DESC
                 LIMIT 1",
                [tweet_row_id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, Option<String>>(1)?,
                        row.get::<_, String>(2)?,
                    ))
                },
            )
            .optional()?;
        let ledger_delivery_info: Option<(String, String)> = self
            .connection
            .query_row(
                "SELECT CAST(d.message_id AS TEXT), d.chat_id
                 FROM tg_deliveries d
                 WHERE d.tweet_id = ?1
                   AND d.delivery_state = 'active'
                 ORDER BY d.is_caption_carrier DESC, d.message_id ASC
                 LIMIT 1",
                [&tweet_id],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )
            .optional()?;
        let (telegram_delivery_state, telegram_message_id, telegram_chat_id) = match outbox_info {
            Some((state, msg_id, chat_id)) if state == "SENT" => {
                let resolved_msg_id =
                    msg_id.or_else(|| ledger_delivery_info.as_ref().map(|(id, _)| id.clone()));
                (Some("sent".to_owned()), resolved_msg_id, Some(chat_id))
            }
            other => {
                if let Some((msg_id, chat_id)) = ledger_delivery_info {
                    (Some("sent".to_owned()), Some(msg_id), Some(chat_id))
                } else if let Some((state, msg_id, chat_id)) = other {
                    let normalized = match state.as_str() {
                        "SENT" => "sent",
                        "QUEUED" | "IN_FLIGHT" | "RETRY_WAIT" => "pending",
                        "FAILED_PERMANENT" | "UNKNOWN" => "failed_or_unknown",
                        _ => "unsent",
                    };
                    (Some(normalized.to_owned()), msg_id, Some(chat_id))
                } else {
                    (Some("unsent".to_owned()), None, None)
                }
            }
        };

        Ok(Some(ArchivedLibraryDetail {
            card: ArchivedLibraryCard {
                tweet_id,
                username,
                display_name,
                text,
                created_at,
                archived_at,
                archive_directory,
                media_count,
                media_kinds,
                preview_relative_path,
                tags,
                telegram_delivery_state,
                telegram_message_id,
                telegram_chat_id,
                local_media_purged_at,
            },
            media,
        }))
    }

    /// Resolve the archived reply chain (up and down) and quoted tweet of `tweet_id`.
    pub fn get_archived_tweet_context(
        &self,
        tweet_id: &str,
    ) -> Result<Option<ArchivedTweetContext>, StorageError> {
        use rusqlite::OptionalExtension;
        use std::collections::HashSet;

        let tweet_id = tweet_id.trim();
        type RelationIds = (Option<String>, Option<String>);
        let relations = |id: &str| -> Result<Option<RelationIds>, StorageError> {
            Ok(self
                .connection
                .query_row(
                    "SELECT reply_to_tweet_id, quoted_tweet_id FROM tweets WHERE tweet_id = ?1 AND archived_at IS NOT NULL",
                    [id],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()?)
        };
        let Some((reply_to, quoted_id)) = relations(tweet_id)? else {
            return Ok(None);
        };

        let mut visited: HashSet<String> = HashSet::from([tweet_id.to_owned()]);
        let mut ancestors: Vec<ArchivedLibraryDetail> = Vec::new();
        let mut missing_ancestor_id = None;
        let mut cursor = reply_to;
        while let Some(parent_id) = cursor.take() {
            if ancestors.len() >= CONTEXT_MAX_ANCESTORS || !visited.insert(parent_id.clone()) {
                break;
            }
            match self.get_archived_tweet_detail(&parent_id)? {
                Some(detail) => {
                    cursor = relations(&parent_id)?.and_then(|(parent_reply, _)| parent_reply);
                    ancestors.push(detail);
                }
                None => {
                    missing_ancestor_id = Some(parent_id);
                }
            }
        }
        ancestors.reverse();

        let mut replies: Vec<ArchivedLibraryDetail> = Vec::new();
        let mut frontier = vec![tweet_id.to_owned()];
        let mut seen: HashSet<String> = HashSet::from([tweet_id.to_owned()]);
        let mut reply_stmt = self.connection.prepare(
            "SELECT tweet_id FROM tweets WHERE reply_to_tweet_id = ?1 AND archived_at IS NOT NULL AND archive_directory IS NOT NULL ORDER BY COALESCE(created_at, archived_at) ASC, id ASC",
        )?;
        'walk: while let Some(parent) = (!frontier.is_empty()).then(|| frontier.remove(0)) {
            let children = reply_stmt
                .query_map([&parent], |row| row.get::<_, String>(0))?
                .collect::<Result<Vec<_>, _>>()?;
            for child in children {
                if replies.len() >= CONTEXT_MAX_REPLIES {
                    break 'walk;
                }
                if !seen.insert(child.clone()) {
                    continue;
                }
                if let Some(detail) = self.get_archived_tweet_detail(&child)? {
                    replies.push(detail);
                    frontier.push(child);
                }
            }
        }

        let quoted = match quoted_id {
            Some(id) if !id.is_empty() => Some(ArchivedQuotedRef {
                detail: self.get_archived_tweet_detail(&id)?,
                tweet_id: id,
            }),
            _ => None,
        };

        Ok(Some(ArchivedTweetContext {
            ancestors,
            missing_ancestor_id,
            replies,
            quoted,
        }))
    }

    /// List distinct historical batch accounts (excluding virtual `@bookmarks` and `@likes`) for incremental watchlist sync.
    pub fn list_known_batch_accounts(
        &self,
        limit: u32,
    ) -> Result<Vec<KnownBatchAccount>, StorageError> {
        let bounded = limit.clamp(1, 200);
        let mut stmt = self.connection.prepare(
            "SELECT username, profile_url, MAX(created_at) AS last_batch_at
             FROM archive_batches
             WHERE LOWER(username) NOT IN ('bookmarks', 'likes')
             GROUP BY LOWER(username)
             ORDER BY last_batch_at DESC
             LIMIT ?1",
        )?;
        let rows = stmt
            .query_map([i64::from(bounded)], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut accounts = Vec::with_capacity(rows.len());
        for (username, profile_url, last_batch_at) in rows {
            let last_archived_at = self.account_last_archived_at(&username)?;
            accounts.push(KnownBatchAccount {
                username,
                profile_url,
                last_batch_at,
                last_archived_at,
            });
        }
        Ok(accounts)
    }
}

#[cfg(test)]
mod telegram_filter_tests {
    use super::*;

    fn seed_archived_tweet(db: &Database, tweet_id: &str, dir: &str) -> i64 {
        db.connection
            .execute(
                "INSERT INTO tweets (
                    tweet_id, canonical_url, tweet_type, archived_at, archive_directory, created_at, updated_at
                 ) VALUES (?1, ?2, 'tweet', '2026-10-01T00:00:00Z', ?3, '2026-10-01T00:00:00Z', '2026-10-01T00:00:00Z')",
                rusqlite::params![tweet_id, format!("https://x.com/u/status/{tweet_id}"), dir],
            )
            .expect("insert tweet");
        db.connection.last_insert_rowid()
    }

    fn seed_outbox(
        db: &Database,
        bot: &str,
        chat: &str,
        tweet_row_id: i64,
        key: &str,
        state: &str,
        msg_id: Option<&str>,
    ) {
        db.connection
            .execute(
                "INSERT INTO telegram_outbox (
                    bot_identity, target_scope, chat_id, idempotency_key, request_fingerprint, message_kind,
                    tweet_id, state, telegram_message_id, created_at, updated_at
                 ) VALUES (?1, 'chat', ?2, ?3, 'fp', 'text', ?4, ?5, ?6, '2026-10-01T00:00:00Z', '2026-10-01T00:00:00Z')",
                rusqlite::params![bot, chat, key, tweet_row_id, state, msg_id],
            )
            .expect("insert outbox");
    }

    #[test]
    fn library_filters_unsent_sent_and_failed_or_unknown() {
        let db = Database::open_in_memory().expect("db");
        let t1 = seed_archived_tweet(&db, "1001", "a/1001");
        let t2 = seed_archived_tweet(&db, "1002", "a/1002");
        let t3 = seed_archived_tweet(&db, "1003", "a/1003");
        let _t4 = seed_archived_tweet(&db, "1004", "a/1004");

        seed_outbox(&db, "botA", "-100", t1, "k1", "SENT", Some("55"));
        seed_outbox(&db, "botA", "-100", t2, "k2", "QUEUED", None);
        seed_outbox(&db, "botA", "-100", t3, "k3", "UNKNOWN", None);

        let unsent = db
            .query_archived_library(&ArchivedLibraryFilter {
                telegram_status: Some(TelegramLibraryFilter::Unsent),
                telegram_bot_identity: Some("botA".to_owned()),
                telegram_chat_id: Some("-100".to_owned()),
                limit: 20,
                ..Default::default()
            })
            .expect("unsent query");
        assert_eq!(unsent.telegram_unsent_count, 2); // t3 (UNKNOWN) + t4 (no row)
        assert_eq!(unsent.total, 2);

        let sent = db
            .query_archived_library(&ArchivedLibraryFilter {
                telegram_status: Some(TelegramLibraryFilter::Sent),
                telegram_bot_identity: Some("botA".to_owned()),
                telegram_chat_id: Some("-100".to_owned()),
                limit: 20,
                ..Default::default()
            })
            .expect("sent query");
        assert_eq!(sent.total, 1);
        assert_eq!(sent.items[0].tweet_id, "1001");
        assert_eq!(
            sent.items[0].telegram_delivery_state.as_deref(),
            Some("sent")
        );
        assert_eq!(sent.items[0].telegram_message_id.as_deref(), Some("55"));

        assert!(
            db.all_outbox_entries_confirmed_for_tweet("botA", "-100", t1)
                .unwrap()
        );
        assert!(
            !db.all_outbox_entries_confirmed_for_tweet("botA", "-100", t3)
                .unwrap()
        );
        assert!(
            db.mark_tweet_local_media_purged(t1, "2026-10-02T00:00:00Z")
                .unwrap()
        );
        let detail = db.get_archived_tweet_detail("1001").unwrap().unwrap();
        assert_eq!(
            detail.card.local_media_purged_at.as_deref(),
            Some("2026-10-02T00:00:00Z")
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries_archived_library_with_filters_and_pagination() {
        let db = Database::open_in_memory().expect("open in-memory db");
        let alice = db
            .upsert_user(
                "100",
                Some("alice"),
                Some("Alice Art"),
                "2026-12-10T09:00:00Z",
            )
            .expect("upsert alice");
        let bob = db
            .upsert_user(
                "200",
                Some("bob"),
                Some("Bob Video"),
                "2026-12-10T09:00:00Z",
            )
            .expect("upsert bob");

        let t1 = db
            .insert_tweet_for_user(
                "1001",
                "https://x.com/alice/status/1001",
                "post",
                "Sunset illustration",
                Some(alice),
                "2026-12-10T09:30:00Z",
            )
            .expect("insert t1");
        db.connection
            .execute(
                "UPDATE tweets SET archive_directory = 'alice/1001', archived_at = '2026-12-10T10:00:00Z' WHERE id = ?1",
                [t1],
            )
            .expect("mark t1 archived");
        db.connection
            .execute(
                "INSERT INTO media (tweet_id, media_index, media_type, relative_path, mime_type, size_bytes, created_at, updated_at) VALUES (?1, 1, 'photo', '01.jpg', 'image/jpeg', 1024, '2026-12-10T10:00:00Z', '2026-12-10T10:00:00Z')",
                [t1],
            )
            .expect("insert m1");

        let t2 = db
            .insert_tweet_for_user(
                "1002",
                "https://x.com/bob/status/1002",
                "post",
                "Launch clip",
                Some(bob),
                "2026-12-10T10:30:00Z",
            )
            .expect("insert t2");
        db.connection
            .execute(
                "UPDATE tweets SET archive_directory = 'bob/1002', archived_at = '2026-12-10T11:00:00Z' WHERE id = ?1",
                [t2],
            )
            .expect("mark t2 archived");
        db.connection
            .execute(
                "INSERT INTO media (tweet_id, media_index, media_type, relative_path, mime_type, size_bytes, created_at, updated_at) VALUES (?1, 1, 'video', '01.mp4', 'video/mp4', 4096, '2026-12-10T11:00:00Z', '2026-12-10T11:00:00Z')",
                [t2],
            )
            .expect("insert m2");

        let all = db
            .query_archived_library(&ArchivedLibraryFilter {
                limit: 20,
                ..Default::default()
            })
            .expect("query all");
        assert_eq!(all.total, 2);
        assert_eq!(all.items[0].tweet_id, "1002");
        assert_eq!(all.items[1].tweet_id, "1001");
        assert_eq!(
            all.items[1].preview_relative_path.as_deref(),
            Some("01.jpg")
        );

        let images_only = db
            .query_archived_library(&ArchivedLibraryFilter {
                media_kind: Some("image".to_owned()),
                limit: 20,
                ..Default::default()
            })
            .expect("query images");
        assert_eq!(images_only.total, 1);
        assert_eq!(images_only.items[0].tweet_id, "1001");

        let keyword = db
            .query_archived_library(&ArchivedLibraryFilter {
                query: Some("launch".to_owned()),
                limit: 20,
                ..Default::default()
            })
            .expect("query keyword");
        assert_eq!(keyword.total, 1);
        assert_eq!(keyword.items[0].tweet_id, "1002");
    }

    #[test]
    fn library_treats_active_tg_deliveries_as_sent_and_excludes_from_unsent() {
        use crate::NewTgDelivery;
        use rusqlite::params;
        let db = Database::open_in_memory().expect("db");
        for (id, dir) in [("3001", "u/3001"), ("3002", "u/3002"), ("3003", "u/3003")] {
            db.connection
                .execute(
                    "INSERT INTO tweets (
                        tweet_id, canonical_url, tweet_type, archived_at, archive_directory, created_at, updated_at
                    ) VALUES (?1, ?2, 'post', '2026-12-10T10:00:00Z', ?3, '2026-12-10T10:00:00Z', '2026-12-10T10:00:00Z')",
                    params![id, format!("https://x.com/u/status/{id}"), dir],
                )
                .expect("insert tweet");
        }
        // 3001: backfilled active delivery in tg_deliveries (no telegram_outbox row)
        db.record_tg_delivery(&NewTgDelivery {
            tweet_id: "3001".into(),
            media_asset_id: None,
            chat_id: "-100999".into(),
            message_id: 8801,
            media_group_id: None,
            group_chunk_index: 0,
            is_caption_carrier: true,
            upload_mode: "photo".into(),
            file_unique_id: None,
            caption_template_ver: None,
            delivery_state: "active".into(),
            source: "reconcile_import".into(),
            sent_at: "2026-12-10T10:05:00Z".into(),
            last_verified_at: Some("2026-12-10T10:05:00Z".into()),
        })
        .expect("record active delivery");
        // 3002: remote-deleted delivery must still be counted as unsent
        db.record_tg_delivery(&NewTgDelivery {
            tweet_id: "3002".into(),
            media_asset_id: None,
            chat_id: "-100999".into(),
            message_id: 8802,
            media_group_id: None,
            group_chunk_index: 0,
            is_caption_carrier: true,
            upload_mode: "photo".into(),
            file_unique_id: None,
            caption_template_ver: None,
            delivery_state: "deleted_remote".into(),
            source: "reconcile_import".into(),
            sent_at: "2026-12-10T10:05:00Z".into(),
            last_verified_at: Some("2026-12-10T10:05:00Z".into()),
        })
        .expect("record deleted delivery");

        let unsent = db
            .query_archived_library(&ArchivedLibraryFilter {
                telegram_status: Some(TelegramLibraryFilter::Unsent),
                telegram_chat_id: Some("-100999".into()),
                limit: 20,
                ..Default::default()
            })
            .expect("unsent query");
        assert_eq!(unsent.telegram_unsent_count, 2);
        assert_eq!(unsent.total, 2);
        assert!(unsent.items.iter().all(|c| c.tweet_id != "3001"));

        let sent = db
            .query_archived_library(&ArchivedLibraryFilter {
                telegram_status: Some(TelegramLibraryFilter::Sent),
                telegram_chat_id: Some("-100999".into()),
                limit: 20,
                ..Default::default()
            })
            .expect("sent query");
        assert_eq!(sent.total, 1);
        assert_eq!(sent.items[0].tweet_id, "3001");
        assert_eq!(
            sent.items[0].telegram_delivery_state.as_deref(),
            Some("sent")
        );
        assert_eq!(sent.items[0].telegram_message_id.as_deref(), Some("8801"));

        let unsent_ids = db
            .list_unsent_archived_tweet_ids(None, Some("-100999"), 20)
            .expect("unsent ids");
        assert_eq!(unsent_ids.len(), 2);
        assert!(!unsent_ids.contains(&"3001".to_owned()));
    }

    #[test]
    fn fts5_migration_backfill_triggers_and_multilingual_search() {
        use rusqlite::Connection;

        // Upgrade a pre-0025 DB containing an archived tweet.
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             CREATE TABLE schema_migrations (version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL);",
        )
        .unwrap();
        for (idx, sql) in crate::connection::MIGRATIONS.iter().take(24).enumerate() {
            let ver = (idx + 1) as i64;
            conn.execute_batch(sql).unwrap();
            conn.execute(
                "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, '2026-12-01T00:00:00Z')",
                [ver],
            )
            .unwrap();
        }
        conn.execute_batch(
            "INSERT INTO users (id, x_user_id, stable_directory_name, first_seen_at, last_seen_at, created_at, updated_at)
             VALUES (1, '10', 'alice', 'now', 'now', 'now', 'now');
             INSERT INTO user_names (user_id, username, display_name, source, observed_at)
             VALUES (1, 'alice_dev', 'Alice 航天', 'profile', 'now');
             INSERT INTO tweets (id, tweet_id, user_id, canonical_url, tweet_type, text, archive_directory, archived_at, created_at, updated_at)
             VALUES (1, '100', 1, 'https://x.com/alice/status/100', 'post', 'Starship 星舰发射 ロケット発射 AI \"a:b* (c)\"', 'alice/100', '2026-12-01T00:00:00Z', 'now', 'now');",
        )
        .unwrap();

        let prepared = crate::connection::prepare(conn).unwrap();
        let db = Database {
            connection: prepared,
        };

        let search = |q: &str| {
            db.query_archived_library(&ArchivedLibraryFilter {
                query: Some(q.to_owned()),
                limit: 20,
                ..Default::default()
            })
            .expect("query")
            .total
        };

        // Backfilled English, Chinese, Japanese, short-term LIKE fallback, and special chars.
        assert_eq!(search("Starship"), 1);
        assert_eq!(search("星舰发射"), 1);
        assert_eq!(search("ロケット発射"), 1);
        assert_eq!(search("AI"), 1);
        assert_eq!(search("火箭"), 0);
        assert_eq!(search("\"a:b* (c)\""), 1);

        // Tag attach & rename trigger sync into tweets_fts.
        let tag_id = db.upsert_tag("航天科技", "now").unwrap();
        db.attach_tag(1, tag_id).unwrap();
        assert_eq!(search("航天科技"), 1);
        db.connection
            .execute("UPDATE tags SET name = '深空探测' WHERE id = ?1", [tag_id])
            .unwrap();
        assert_eq!(search("深空探测"), 1);

        // New tweet replying to tweet 100 inherits reply text into FTS5.
        let t2 = db
            .insert_tweet_for_user(
                "200",
                "https://x.com/alice/status/200",
                "reply",
                "follow up",
                Some(1),
                "now",
            )
            .unwrap();
        db.connection
            .execute(
                "UPDATE tweets SET archive_directory = 'alice/200', archived_at = '2026-12-02T00:00:00Z', reply_to_tweet_id = '100' WHERE id = ?1",
                [t2],
            )
            .unwrap();
        assert_eq!(search("Starship"), 2);

        // DELETE trigger removes from tweets_fts.
        db.connection
            .execute("DELETE FROM tweets WHERE id = ?1", [t2])
            .unwrap();
        assert_eq!(search("Starship"), 1);
    }

    #[test]
    fn storage_stats_and_purge_candidates_protect_unconfirmed_and_recent_tweets() {
        let db = Database::open_in_memory().unwrap();
        let u1 = db
            .upsert_user("1", Some("alice"), Some("Alice"), "now")
            .unwrap();

        let make_tweet = |tid: &str, size: i64| {
            let row = db
                .insert_tweet_for_user(
                    tid,
                    &format!("https://x.com/alice/status/{tid}"),
                    "post",
                    tid,
                    Some(u1),
                    "2026-10-01T00:00:00Z",
                )
                .unwrap();
            db.connection
                .execute(
                    "UPDATE tweets SET archive_directory = ?1, archived_at = '2026-10-01T00:00:00Z' WHERE id = ?2",
                    rusqlite::params![format!("alice/{tid}"), row],
                )
                .unwrap();
            db.connection
                .execute(
                    "INSERT INTO media (tweet_id, media_index, media_type, relative_path, size_bytes, created_at, updated_at)
                     VALUES (?1, 1, 'photo', ?2, ?3, 'now', 'now')",
                    rusqlite::params![row, format!("alice/{tid}/01.jpg"), size],
                )
                .unwrap();
            row
        };

        // t1: confirmed via tg_deliveries, old enough -> PURGEABLE
        let _t1 = make_tweet("101", 1000);
        db.record_tg_delivery(&crate::NewTgDelivery {
            tweet_id: "101".into(),
            media_asset_id: None,
            chat_id: "-1001".into(),
            message_id: 1,
            media_group_id: None,
            group_chunk_index: 0,
            is_caption_carrier: true,
            upload_mode: "photo".into(),
            file_unique_id: None,
            caption_template_ver: None,
            delivery_state: crate::DELIVERY_STATE_ACTIVE.into(),
            source: crate::DELIVERY_SOURCE_BOT_PUSH.into(),
            sent_at: "2026-10-05T00:00:00Z".into(),
            last_verified_at: None,
        })
        .unwrap();

        // t2: confirmed via tg_deliveries, but too recent -> PROTECTED
        let _t2 = make_tweet("102", 2000);
        db.record_tg_delivery(&crate::NewTgDelivery {
            tweet_id: "102".into(),
            media_asset_id: None,
            chat_id: "-1001".into(),
            message_id: 2,
            media_group_id: None,
            group_chunk_index: 0,
            is_caption_carrier: true,
            upload_mode: "photo".into(),
            file_unique_id: None,
            caption_template_ver: None,
            delivery_state: crate::DELIVERY_STATE_ACTIVE.into(),
            source: crate::DELIVERY_SOURCE_BOT_PUSH.into(),
            sent_at: "2026-12-15T00:00:00Z".into(),
            last_verified_at: None,
        })
        .unwrap();

        // t3: unsent -> PROTECTED
        let _t3 = make_tweet("103", 3000);

        // t4: RETRY_WAIT outbox row -> PROTECTED
        let t4 = make_tweet("104", 4000);
        db.connection
            .execute(
                "INSERT INTO telegram_outbox (bot_identity, target_scope, chat_id, idempotency_key, request_fingerprint, message_kind, config_version, plan_version, plan_order, tweet_id, state, attempt_count, request_started, created_at, updated_at)
                 VALUES ('bot1', '-1001:none', '-1001', 'k4', 'f4', 'media', 1, 3, 0, ?1, 'RETRY_WAIT', 1, 0, '2026-10-01T00:00:00Z', '2026-10-01T00:00:00Z')",
                [t4],
            )
            .unwrap();

        // t5: legacy_unverified_tg = 1 without tg_deliveries -> PROTECTED
        let t5 = make_tweet("105", 5000);
        db.connection
            .execute(
                "UPDATE tweets SET legacy_unverified_tg = 1 WHERE id = ?1",
                [t5],
            )
            .unwrap();

        let stats = db.library_storage_stats().unwrap();
        assert_eq!(stats.total_tweets, 5);
        assert_eq!(stats.sent_unpurged_tweets, 2);
        assert_eq!(stats.pending_tweets, 1);
        assert_eq!(stats.total_bytes, 15_000);
        assert_eq!(stats.by_author.len(), 1);

        let purgeable = db
            .list_purgeable_confirmed_tweets("2026-11-21T00:00:00Z")
            .unwrap();
        assert_eq!(purgeable.len(), 1);
        assert_eq!(purgeable[0].tweet_id, "101");
    }
}
