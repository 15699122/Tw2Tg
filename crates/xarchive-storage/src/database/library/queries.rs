use rusqlite::{params_from_iter, types::Value};

use crate::{Database, StorageError};

use super::{
    ArchivedLibraryCard, ArchivedLibraryDetail, ArchivedLibraryFilter, ArchivedLibraryMediaItem,
    ArchivedLibraryPage, ArchivedQuotedRef, ArchivedTweetContext, CONTEXT_MAX_ANCESTORS,
    CONTEXT_MAX_REPLIES, KnownBatchAccount, TelegramLibraryFilter, build_fts5_match_query,
    escape_like_pattern,
};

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
