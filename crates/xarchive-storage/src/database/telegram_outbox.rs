//! Telegram outbox and bot-isolated `file_id` cache persistence (plan
//! TG-04 / TG-05), implemented on top of the additive `0007` migration.
//!
//! Timestamps are stored as text and compared lexicographically, so callers
//! must pass one consistently formatted, monotonically ordered UTC form
//! (the convention the existing job and send-state rows already use).

use rusqlite::{OptionalExtension, Row, params};

use crate::{Database, StorageError};

use xarchive_telegram::{
    CachedFileId, FileCacheKey, FileIdCacheStore, MediaKind, NewOutboxEntry, OutboxEntry,
    OutboxState, SendStateError, TelegramOutboxStore, UNKNOWN_REASON_LEASE_EXPIRED,
};

const OUTBOX_COLUMNS: &str = "id, bot_identity, target_scope, chat_id, message_thread_id, idempotency_key, \
     request_fingerprint, message_kind, config_version, plan_version, plan_order, tweet_id, \
     media_reference, content_sha256, payload_schema_version, payload_json, state, attempt_count, claim_token, claim_expires_at, \
     request_started, next_retry_at, telegram_message_id, results_json, last_error_code, \
     last_error_message, unknown_reason, created_at, updated_at";

fn outbox_error(error: rusqlite::Error) -> SendStateError {
    SendStateError::Store(error.to_string())
}

fn media_kind_text(kind: MediaKind) -> Result<String, SendStateError> {
    serde_json::to_value(kind)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .ok_or_else(|| SendStateError::Store("invalid media kind".to_owned()))
}

fn outbox_from_row(row: &Row<'_>) -> Result<OutboxEntry, SendStateError> {
    // Column order is fixed by OUTBOX_COLUMNS. A mapping or decode error is a
    // store fault, never a silently defaulted row.
    macro_rules! field {
        ($index:expr) => {
            row.get($index)
                .map_err(|error| SendStateError::Store(error.to_string()))?
        };
    }
    let state_value: String = field!(16);
    let state = OutboxState::parse(&state_value)
        .ok_or_else(|| SendStateError::Store(format!("invalid outbox state: {state_value}")))?;
    let request_started: i64 = field!(20);
    let attempt_count: i64 = field!(17);
    Ok(OutboxEntry {
        id: field!(0),
        bot_identity: field!(1),
        target_scope: field!(2),
        chat_id: field!(3),
        message_thread_id: field!(4),
        idempotency_key: field!(5),
        request_fingerprint: field!(6),
        message_kind: field!(7),
        config_version: field!(8),
        plan_version: field!(9),
        plan_order: field!(10),
        tweet_id: field!(11),
        media_reference: field!(12),
        content_sha256: field!(13),
        payload_schema_version: field!(14),
        payload_json: field!(15),
        state,
        attempt_count: u32::try_from(attempt_count).unwrap_or(0),
        claim_token: field!(18),
        claim_expires_at: field!(19),
        request_started: request_started != 0,
        next_retry_at: field!(21),
        telegram_message_id: field!(22),
        results_json: field!(23),
        last_error_code: field!(24),
        last_error_message: field!(25),
        unknown_reason: field!(26),
        created_at: field!(27),
        updated_at: field!(28),
    })
}

impl Database {
    /// Commit journal progress and its complete outbox plan together. Callers
    /// must derive entries from the persisted immutable journal snapshot.
    pub fn enqueue_archived_intent(
        &self,
        tweet_id: i64,
        entries: Vec<NewOutboxEntry>,
        now: &str,
    ) -> Result<Vec<i64>, SendStateError> {
        let transaction = self
            .connection
            .unchecked_transaction()
            .map_err(outbox_error)?;
        let intent = self
            .telegram_archive_intent(tweet_id)
            .map_err(|error| SendStateError::Store(error.to_string()))?
            .ok_or_else(|| SendStateError::Store("archive intent missing".into()))?;
        if !matches!(intent.state.as_str(), "ARCHIVED" | "QUEUED") {
            return Err(SendStateError::Store(
                "archive intent is not archived".into(),
            ));
        }
        let mut ids = Vec::with_capacity(entries.len());
        for entry in entries {
            if entry.tweet_id != Some(tweet_id)
                || Some(entry.bot_identity.as_str()) != intent.bot_identity.as_deref()
                || Some(entry.chat_id.as_str()) != intent.chat_id.as_deref()
                || entry.message_thread_id != intent.message_thread_id
                || Some(entry.config_version) != intent.config_revision
                || entry.plan_version != intent.plan_version
            {
                return Err(SendStateError::Store(
                    "outbox plan does not match archive intent".into(),
                ));
            }
            let existing = self
                .connection
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM telegram_outbox WHERE bot_identity = ?1 AND target_scope = ?2 AND idempotency_key = ?3)",
                    rusqlite::params![entry.bot_identity, entry.target_scope, entry.idempotency_key],
                    |row| row.get::<_, bool>(0),
                )
                .map_err(outbox_error)?;
            let id = self.enqueue_outbox(entry)?;
            // Only newly materialized rows receive initial authority. Replaying
            // a journal must never resume a historical row after rotation.
            if !existing {
                self.connection.execute(
                    "INSERT INTO telegram_resume_authorizations(generation, outbox_id, granted_at) SELECT generation, ?1, ?2 FROM telegram_credential_generations WHERE status = 'ACTIVE' AND bot_identity = ?3",
                    rusqlite::params![id, now, intent.bot_identity],
                ).map_err(outbox_error)?;
            }
            ids.push(id);
        }
        if intent.state == "ARCHIVED" {
            let changed = self
                .transition_telegram_archive_intent(tweet_id, "ARCHIVED", "QUEUED", now)
                .map_err(|error| SendStateError::Store(error.to_string()))?;
            if !changed {
                return Err(SendStateError::Store(
                    "archive intent changed during enqueue".into(),
                ));
            }
        }
        transaction.commit().map_err(outbox_error)?;
        Ok(ids)
    }

    /// Materialize one complete plan atomically. A conflicting row or write
    /// failure rolls back every new row, so a sender cannot observe half a plan.
    pub fn enqueue_outbox_batch(
        &self,
        entries: Vec<NewOutboxEntry>,
    ) -> Result<Vec<i64>, SendStateError> {
        let transaction = self
            .connection
            .unchecked_transaction()
            .map_err(outbox_error)?;
        let mut ids = Vec::with_capacity(entries.len());
        for entry in entries {
            ids.push(self.enqueue_outbox(entry)?);
        }
        transaction.commit().map_err(outbox_error)?;
        Ok(ids)
    }

    /// The outbox row a claim token currently owns, if any.
    fn claimed_entry(&self, claim_token: &str) -> Result<Option<OutboxEntry>, SendStateError> {
        let sql = format!("SELECT {OUTBOX_COLUMNS} FROM telegram_outbox WHERE claim_token = ?1");
        let mut statement = self.connection.prepare(&sql).map_err(outbox_error)?;
        let mut rows = statement
            .query(params![claim_token])
            .map_err(outbox_error)?;
        let Some(row) = rows.next().map_err(outbox_error)? else {
            return Ok(None);
        };
        outbox_from_row(row).map(Some)
    }

    /// Applies a transition to exactly the row the caller still owns. The
    /// statement binds `?1` to `claim_token` itself; every later write must
    /// therefore guard on it, so an expired claim can never overwrite the
    /// facts recorded by the worker that reclaimed the entry.
    fn update_claimed(
        &self,
        claim_token: &str,
        statement_sql: &str,
        trailing: &[&dyn rusqlite::ToSql],
    ) -> Result<(), SendStateError> {
        let mut parameters: Vec<&dyn rusqlite::ToSql> = Vec::with_capacity(trailing.len() + 1);
        parameters.push(&claim_token);
        parameters.extend_from_slice(trailing);
        let fenced_statement = format!(
            "{statement_sql} AND (claim_generation IS NULL OR EXISTS (SELECT 1 FROM telegram_credential_generations g WHERE g.generation = telegram_outbox.claim_generation AND g.status = 'ACTIVE' AND g.bot_identity = telegram_outbox.bot_identity))"
        );
        let changed = self
            .connection
            .execute(&fenced_statement, rusqlite::params_from_iter(parameters))
            .map_err(outbox_error)?;
        if changed == 0 {
            return Err(SendStateError::StaleClaim);
        }
        Ok(())
    }

    /// Outbox rows of one bot for a Tweet, in plan order: the data source for
    /// the task send-state projection (plan TG-06). Rows of other bots are
    /// never mixed in.
    pub fn list_outbox_for_tweet(
        &self,
        bot_identity: &str,
        tweet_id: i64,
    ) -> Result<Vec<OutboxEntry>, StorageError> {
        let sql = format!(
            "SELECT {OUTBOX_COLUMNS} FROM telegram_outbox \
             WHERE bot_identity = ?1 AND tweet_id = ?2 \
             ORDER BY plan_order ASC, id ASC"
        );
        let mut statement = self.connection.prepare(&sql)?;
        let mut rows = statement.query(params![bot_identity, tweet_id])?;
        let mut entries = Vec::new();
        while let Some(row) = rows.next()? {
            entries.push(
                outbox_from_row(row)
                    .map_err(|error| StorageError::InvalidState(error.to_string()))?,
            );
        }
        Ok(entries)
    }

    pub fn list_all_outbox_for_tweet(
        &self,
        tweet_id: i64,
    ) -> Result<Vec<OutboxEntry>, StorageError> {
        let mut statement = self.connection.prepare(&format!(
            "SELECT {OUTBOX_COLUMNS} FROM telegram_outbox WHERE tweet_id = ?1 ORDER BY id"
        ))?;
        let mut rows = statement.query([tweet_id])?;
        let mut entries = Vec::new();
        while let Some(row) = rows.next()? {
            entries.push(
                outbox_from_row(row)
                    .map_err(|error| StorageError::InvalidState(error.to_string()))?,
            );
        }
        Ok(entries)
    }
}

impl TelegramOutboxStore for Database {
    fn enqueue_outbox(&self, entry: NewOutboxEntry) -> Result<i64, SendStateError> {
        self.connection
            .execute(
                "INSERT INTO telegram_outbox \
                     (bot_identity, target_scope, chat_id, message_thread_id, idempotency_key, \
                      request_fingerprint, message_kind, config_version, plan_version, \
                      plan_order, tweet_id, media_reference, content_sha256, \
                      payload_schema_version, payload_json, state, attempt_count, \
                      request_started, created_at, updated_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, 'QUEUED', 0, 0, ?16, ?16) \
                 ON CONFLICT(bot_identity, target_scope, idempotency_key) DO NOTHING",
                params![
                    entry.bot_identity,
                    entry.target_scope,
                    entry.chat_id,
                    entry.message_thread_id,
                    entry.idempotency_key,
                    entry.request_fingerprint,
                    entry.message_kind,
                    entry.config_version,
                    entry.plan_version,
                    entry.plan_order,
                    entry.tweet_id,
                    entry.media_reference,
                    entry.content_sha256,
                    entry.payload_schema_version,
                    entry.payload_json,
                    entry.created_at,
                ],
            )
            .map_err(outbox_error)?;
        // A repeated identity is only idempotent if it names the same content
        // and payload schema. Never silently reuse a prior result for a new plan.
        let existing = self
            .connection
            .query_row(
                "SELECT id, request_fingerprint, payload_schema_version, payload_json \
                 FROM telegram_outbox \
                 WHERE bot_identity = ?1 AND target_scope = ?2 AND idempotency_key = ?3",
                params![
                    entry.bot_identity,
                    entry.target_scope,
                    entry.idempotency_key
                ],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, Option<i64>>(2)?,
                        row.get::<_, Option<String>>(3)?,
                    ))
                },
            )
            .map_err(outbox_error)?;
        match existing {
            (id, fingerprint, Some(schema), Some(payload))
                if fingerprint == entry.request_fingerprint
                    && schema == entry.payload_schema_version
                    && payload == entry.payload_json =>
            {
                Ok(id)
            }
            _ => Err(SendStateError::IdempotencyConflict),
        }
    }

    fn claim_due_outbox(
        &self,
        bot_identity: &str,
        claim_token: &str,
        now: &str,
        lease_until: &str,
    ) -> Result<Option<OutboxEntry>, SendStateError> {
        // One atomic UPDATE: the sub-select picks the oldest due entry and
        // the state guard keeps it to a single winner, so two workers racing
        // the same row can never both claim it. A row whose earlier sibling in
        // the same archive is not yet SENT is skipped, so a paused or UNKNOWN
        // unit never lets the rest of that archive overtake it.
        let changed = self
            .connection
            .execute(
                "UPDATE telegram_outbox \
                 SET state = 'IN_FLIGHT', claim_token = ?2, claim_expires_at = ?4, \
                     request_started = 0, attempt_count = attempt_count + 1, updated_at = ?3 \
                 WHERE id = ( \
                     SELECT id FROM telegram_outbox c \
                     WHERE c.bot_identity = ?1 \
                       AND (c.bot_identity NOT LIKE 'telegram-bot:%' OR EXISTS ( \
                           SELECT 1 FROM telegram_resume_authorizations a \
                           JOIN telegram_credential_generations g ON g.generation = a.generation \
                           WHERE a.outbox_id = c.id AND g.status = 'ACTIVE' \
                             AND g.bot_identity = c.bot_identity \
                       )) \
                       AND c.state IN ('QUEUED', 'RETRY_WAIT') \
                       AND (c.next_retry_at IS NULL OR c.next_retry_at <= ?3) \
                       AND (c.tweet_id IS NULL OR NOT EXISTS ( \
                           SELECT 1 FROM telegram_outbox p \
                           WHERE p.bot_identity = c.bot_identity \
                             AND p.target_scope = c.target_scope \
                             AND p.tweet_id = c.tweet_id \
                             AND p.plan_order < c.plan_order \
                             AND p.state <> 'SENT' \
                       )) \
                     ORDER BY c.plan_order ASC, c.id ASC \
                     LIMIT 1 \
                 ) \
                 AND state IN ('QUEUED', 'RETRY_WAIT')",
                params![bot_identity, claim_token, now, lease_until],
            )
            .map_err(outbox_error)?;
        if changed == 0 {
            return Ok(None);
        }
        self.claimed_entry(claim_token)
    }

    fn claim_outbox(
        &self,
        bot_identity: &str,
        idempotency_key: &str,
        claim_token: &str,
        now: &str,
        lease_until: &str,
    ) -> Result<Option<OutboxEntry>, SendStateError> {
        let changed = self
            .connection
            .execute(
                "UPDATE telegram_outbox \
                 SET state = 'IN_FLIGHT', claim_token = ?3, claim_expires_at = ?5, \
                     request_started = 0, attempt_count = attempt_count + 1, updated_at = ?4 \
                 WHERE id = ( \
                     SELECT id FROM telegram_outbox c \
                     WHERE bot_identity = ?1 AND idempotency_key = ?2 \
                       AND (c.bot_identity NOT LIKE 'telegram-bot:%' OR c.state IN ('QUEUED', 'RETRY_WAIT')) \
                       AND (c.bot_identity NOT LIKE 'telegram-bot:%' OR EXISTS ( \
                           SELECT 1 FROM telegram_resume_authorizations a \
                           JOIN telegram_credential_generations g ON g.generation = a.generation \
                           WHERE a.outbox_id = c.id AND g.status = 'ACTIVE' \
                             AND g.bot_identity = c.bot_identity \
                       )) \
                       AND state IN ('QUEUED', 'RETRY_WAIT', 'UNKNOWN') \
                     ORDER BY id ASC LIMIT 1 \
                 ) \
                 AND state IN ('QUEUED', 'RETRY_WAIT', 'UNKNOWN')",
                params![bot_identity, idempotency_key, claim_token, now, lease_until],
            )
            .map_err(outbox_error)?;
        if changed == 0 {
            return Ok(None);
        }
        self.claimed_entry(claim_token)
    }

    fn mark_request_started(&self, claim_token: &str, now: &str) -> Result<(), SendStateError> {
        self.update_claimed(
            claim_token,
            "UPDATE telegram_outbox SET request_started = 1, updated_at = ?2 \
             WHERE claim_token = ?1 AND state = 'IN_FLIGHT' AND claim_expires_at > ?2",
            &[&now],
        )
    }

    fn renew_outbox_claim(
        &self,
        claim_token: &str,
        lease_until: &str,
        now: &str,
    ) -> Result<bool, SendStateError> {
        // Only the current owner of a *still live* in-flight lease may extend
        // it; a lease that already expired belongs to the recovery path, and
        // anything else means the caller no longer holds the claim.
        let changed = self
            .connection
            .execute(
                "UPDATE telegram_outbox SET claim_expires_at = ?2, updated_at = ?3 \
                 WHERE claim_token = ?1 AND state = 'IN_FLIGHT' \
                   AND claim_expires_at IS NOT NULL AND claim_expires_at > ?3 \
                   AND ?2 >= claim_expires_at AND ?2 > ?3 \
                   AND (claim_generation IS NULL OR EXISTS (SELECT 1 FROM telegram_credential_generations g \
                        WHERE g.generation = telegram_outbox.claim_generation AND g.status = 'ACTIVE' \
                          AND g.bot_identity = telegram_outbox.bot_identity))",
                params![claim_token, lease_until, now],
            )
            .map_err(outbox_error)?;
        Ok(changed > 0)
    }

    fn record_outbox_sent(
        &self,
        claim_token: &str,
        telegram_message_id: &str,
        results_json: Option<&str>,
        now: &str,
    ) -> Result<(), SendStateError> {
        let tweet_row_id = self.claimed_outbox_tweet_id(claim_token);
        self.update_claimed(
            claim_token,
            "UPDATE telegram_outbox \
             SET state = 'SENT', telegram_message_id = ?2, results_json = ?3, \
                 claim_token = NULL, claim_expires_at = NULL, next_retry_at = NULL, \
                 last_error_code = NULL, last_error_message = NULL, unknown_reason = NULL, \
                 updated_at = ?4 \
             WHERE claim_token = ?1 AND state = 'IN_FLIGHT' AND claim_expires_at > ?4",
            &[&telegram_message_id, &results_json, &now],
        )?;
        if let Some(tweet_row_id) = tweet_row_id {
            let _ = self.sync_active_telegram_push_job_for_tweet(tweet_row_id, None, now);
        }
        Ok(())
    }

    fn record_outbox_retry(
        &self,
        claim_token: &str,
        next_retry_at: &str,
        error_code: Option<i64>,
        error_message: &str,
        now: &str,
    ) -> Result<(), SendStateError> {
        self.update_claimed(
            claim_token,
            "UPDATE telegram_outbox \
             SET state = 'RETRY_WAIT', next_retry_at = ?2, last_error_code = ?3, \
                 last_error_message = ?4, claim_token = NULL, claim_expires_at = NULL, \
                 updated_at = ?5 \
             WHERE claim_token = ?1 AND state = 'IN_FLIGHT' AND claim_expires_at > ?5",
            &[&next_retry_at, &error_code, &error_message, &now],
        )
    }

    fn record_outbox_unknown(
        &self,
        claim_token: &str,
        reason: &str,
        error_code: Option<i64>,
        error_message: &str,
        now: &str,
    ) -> Result<(), SendStateError> {
        let tweet_row_id = self.claimed_outbox_tweet_id(claim_token);
        self.update_claimed(
            claim_token,
            "UPDATE telegram_outbox \
             SET state = 'UNKNOWN', unknown_reason = ?2, last_error_code = ?3, \
                 last_error_message = ?4, claim_token = NULL, claim_expires_at = NULL, \
                 next_retry_at = NULL, updated_at = ?5 \
             WHERE claim_token = ?1 AND state = 'IN_FLIGHT' AND claim_expires_at > ?5",
            &[&reason, &error_code, &error_message, &now],
        )?;
        if let Some(tweet_row_id) = tweet_row_id {
            let code_str = error_code.map(|c| c.to_string());
            let _ = self.sync_active_telegram_push_job_for_tweet(
                tweet_row_id,
                Some((code_str.as_deref(), error_message)),
                now,
            );
        }
        Ok(())
    }

    fn record_outbox_failed(
        &self,
        claim_token: &str,
        error_code: Option<i64>,
        error_message: &str,
        now: &str,
    ) -> Result<(), SendStateError> {
        let tweet_row_id = self.claimed_outbox_tweet_id(claim_token);
        self.update_claimed(
            claim_token,
            "UPDATE telegram_outbox \
             SET state = 'FAILED_PERMANENT', last_error_code = ?2, last_error_message = ?3, \
                 claim_token = NULL, claim_expires_at = NULL, next_retry_at = NULL, \
                 updated_at = ?4 \
             WHERE claim_token = ?1 AND state = 'IN_FLIGHT' AND claim_expires_at > ?4",
            &[&error_code, &error_message, &now],
        )?;
        if let Some(tweet_row_id) = tweet_row_id {
            let code_str = error_code.map(|c| c.to_string());
            let _ = self.sync_active_telegram_push_job_for_tweet(
                tweet_row_id,
                Some((code_str.as_deref(), error_message)),
                now,
            );
        }
        Ok(())
    }

    fn cancel_outbox(
        &self,
        bot_identity: &str,
        idempotency_key: &str,
        now: &str,
    ) -> Result<bool, SendStateError> {
        // Only a not-yet-sent entry can be cancelled cleanly; a claimed entry
        // that may already be on the wire must go through the UNKNOWN path.
        let changed = self
            .connection
            .execute(
                "UPDATE telegram_outbox \
                 SET state = 'CANCELLED', claim_token = NULL, claim_expires_at = NULL, \
                     next_retry_at = NULL, updated_at = ?3 \
                 WHERE bot_identity = ?1 AND idempotency_key = ?2 \
                   AND state IN ('QUEUED', 'RETRY_WAIT')",
                params![bot_identity, idempotency_key, now],
            )
            .map_err(outbox_error)?;
        Ok(changed > 0)
    }

    fn record_outbox_cancelled(&self, claim_token: &str, now: &str) -> Result<(), SendStateError> {
        let tweet_row_id = self.claimed_outbox_tweet_id(claim_token);
        self.update_claimed(
            claim_token,
            "UPDATE telegram_outbox \
             SET state = 'CANCELLED', claim_token = NULL, claim_expires_at = NULL, \
                 next_retry_at = NULL, updated_at = ?2 \
             WHERE claim_token = ?1 AND state = 'IN_FLIGHT' AND claim_expires_at > ?2",
            &[&now],
        )?;
        if let Some(tweet_row_id) = tweet_row_id {
            let _ = self.sync_active_telegram_push_job_for_tweet(tweet_row_id, None, now);
        }
        Ok(())
    }

    fn recover_outbox_claims(&self, now: &str) -> Result<u64, SendStateError> {
        // Crash recovery (plan TG-04): a claim that expired before the
        // network attempt is retried; one that expired after it started is
        // UNKNOWN and waits for review — never an automatic re-send.
        let resolved = self
            .connection
            .execute(
                &format!(
                    "UPDATE telegram_outbox \
                 SET state = CASE WHEN request_started = 0 THEN 'RETRY_WAIT' ELSE 'UNKNOWN' END, \
                     next_retry_at = CASE WHEN request_started = 0 THEN ?1 ELSE NULL END, \
                     unknown_reason = CASE WHEN request_started = 0 THEN NULL \
                                           ELSE '{UNKNOWN_REASON_LEASE_EXPIRED}' END, \
                     claim_token = NULL, claim_expires_at = NULL, updated_at = ?1 \
                 WHERE state = 'IN_FLIGHT' \
                   AND claim_expires_at IS NOT NULL AND claim_expires_at <= ?1"
                ),
                params![now],
            )
            .map_err(outbox_error)?;
        Ok(resolved as u64)
    }

    fn list_due_outbox(
        &self,
        bot_identity: &str,
        now: &str,
    ) -> Result<Vec<OutboxEntry>, SendStateError> {
        let sql = format!(
            "SELECT {OUTBOX_COLUMNS} FROM telegram_outbox o \
             WHERE o.bot_identity = ?1 \
               AND o.state IN ('QUEUED', 'RETRY_WAIT') \
               AND (o.next_retry_at IS NULL OR o.next_retry_at <= ?2) \
               AND (o.claim_token IS NULL OR o.claim_expires_at IS NULL OR o.claim_expires_at <= ?2) \
               AND (o.tweet_id IS NULL OR NOT EXISTS ( \
                   SELECT 1 FROM telegram_outbox p \
                   WHERE p.bot_identity = o.bot_identity \
                     AND p.target_scope = o.target_scope \
                     AND p.tweet_id = o.tweet_id \
                     AND p.plan_order < o.plan_order \
                     AND p.state <> 'SENT' \
               )) \
             ORDER BY o.plan_order ASC, o.id ASC"
        );
        let mut statement = self.connection.prepare(&sql).map_err(outbox_error)?;
        let mut rows = statement
            .query(params![bot_identity, now])
            .map_err(outbox_error)?;
        let mut entries = Vec::new();
        while let Some(row) = rows.next().map_err(outbox_error)? {
            entries.push(outbox_from_row(row)?);
        }
        Ok(entries)
    }
}

impl FileIdCacheStore for Database {
    fn lookup_file_id(&self, key: &FileCacheKey) -> Result<Option<CachedFileId>, SendStateError> {
        // Bot identity is part of the lookup, so one bot can never reuse
        // another bot's file id (plan TG-05).
        self.connection
            .query_row(
                "SELECT file_id, file_unique_id, file_size, confirmed_at FROM telegram_file_cache \
                 WHERE bot_identity = ?1 AND content_sha256 = ?2 AND media_kind = ?3 \
                   AND representation_version = ?4",
                params![
                    key.bot_identity,
                    key.content_sha256,
                    media_kind_text(key.media_kind)?,
                    key.representation_version
                ],
                |row| {
                    Ok(CachedFileId {
                        file_id: row.get(0)?,
                        file_unique_id: row.get(1)?,
                        file_size: row.get::<_, i64>(2)?.max(0) as u64,
                        confirmed_at: row.get(3)?,
                    })
                },
            )
            .optional()
            .map_err(outbox_error)
    }

    fn store_file_id(
        &self,
        key: &FileCacheKey,
        value: &CachedFileId,
    ) -> Result<(), SendStateError> {
        // Only reached after a confirmed success; a newer confirmation
        // replaces the older one.
        self.connection
            .execute(
                "INSERT INTO telegram_file_cache \
                     (bot_identity, content_sha256, media_kind, representation_version, \
                      file_id, file_unique_id, file_size, confirmed_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8) \
                 ON CONFLICT(bot_identity, content_sha256, media_kind, representation_version) \
                 DO UPDATE SET file_id = excluded.file_id, \
                               file_unique_id = excluded.file_unique_id, \
                               file_size = excluded.file_size, \
                               confirmed_at = excluded.confirmed_at",
                params![
                    key.bot_identity,
                    key.content_sha256,
                    media_kind_text(key.media_kind)?,
                    key.representation_version,
                    value.file_id,
                    value.file_unique_id,
                    i64::try_from(value.file_size)
                        .map_err(|_| SendStateError::Store("file size out of range".to_owned()))?,
                    value.confirmed_at,
                ],
            )
            .map_err(outbox_error)?;
        Ok(())
    }

    fn drop_file_cache_for_bot(&self, bot_identity: &str) -> Result<u64, SendStateError> {
        // Exactly one bot identity; other bots keep their entries.
        let removed = self
            .connection
            .execute(
                "DELETE FROM telegram_file_cache WHERE bot_identity = ?1",
                params![bot_identity],
            )
            .map_err(outbox_error)?;
        Ok(removed as u64)
    }

    fn delete_file_id(&self, key: &FileCacheKey) -> Result<u64, SendStateError> {
        let removed = self
            .connection
            .execute(
                "DELETE FROM telegram_file_cache \
                 WHERE bot_identity = ?1 AND content_sha256 = ?2 AND media_kind = ?3 \
                   AND representation_version = ?4",
                params![
                    key.bot_identity,
                    key.content_sha256,
                    media_kind_text(key.media_kind)?,
                    key.representation_version
                ],
            )
            .map_err(outbox_error)?;
        Ok(removed as u64)
    }
}

impl Database {
    fn claimed_outbox_tweet_id(&self, claim_token: &str) -> Option<i64> {
        self.connection
            .query_row(
                "SELECT tweet_id FROM telegram_outbox WHERE claim_token = ?1 AND state = 'IN_FLIGHT'",
                params![claim_token],
                |row| row.get::<_, Option<i64>>(0),
            )
            .ok()
            .flatten()
    }

    /// Record (or refresh) a visible `telegram_push` job in `jobs` when a user
    /// manually enqueues an archived tweet for Telegram delivery so Task History
    /// tracks it through `TG_MEDIA_UPLOADING` -> `COMPLETE` / `FAILED`.
    pub fn record_or_refresh_manual_telegram_push_job(
        &self,
        tweet_row_id: i64,
        tweet_id: &str,
        now: &str,
    ) -> Result<String, crate::StorageError> {
        if let Some(existing_id) = self
            .connection
            .query_row(
                "SELECT id FROM jobs
                 WHERE tweet_id = ?1
                   AND job_type = 'telegram_push'
                   AND state IN ('QUEUED','TG_METADATA_SENDING','TG_METADATA_SENT','TG_MEDIA_UPLOADING')
                 ORDER BY created_at DESC, id DESC
                 LIMIT 1",
                params![tweet_row_id],
                |row| row.get::<_, String>(0),
            )
            .optional()?
        {
            self.connection.execute(
                "UPDATE jobs SET state = 'TG_MEDIA_UPLOADING', updated_at = ?2 WHERE id = ?1",
                params![existing_id, now],
            )?;
            return Ok(existing_id);
        }
        let existing_count: i64 = self.connection.query_row(
            "SELECT COUNT(*) FROM jobs WHERE tweet_id = ?1 AND job_type = 'telegram_push'",
            params![tweet_row_id],
            |row| row.get(0),
        )?;
        let sanitized_ts: String = now
            .chars()
            .filter(|ch| ch.is_ascii_alphanumeric())
            .collect();
        let job_id = format!(
            "tg-push-{tweet_id}-{sanitized_ts}-{}",
            existing_count.saturating_add(1)
        );
        self.connection.execute(
            "INSERT INTO jobs (id, tweet_id, job_type, state, attempt_count, created_at, started_at, updated_at)
             VALUES (?1, ?2, 'telegram_push', 'TG_MEDIA_UPLOADING', 1, ?3, ?3, ?3)",
            params![job_id, tweet_row_id, now],
        )?;
        Ok(job_id)
    }

    fn sync_active_telegram_push_job_for_tweet(
        &self,
        tweet_row_id: i64,
        failure: Option<(Option<&str>, &str)>,
        now: &str,
    ) -> Result<(), crate::StorageError> {
        let Some((job_id, job_created_at)) = self
            .connection
            .query_row(
                "SELECT id, created_at FROM jobs
                 WHERE tweet_id = ?1
                   AND job_type = 'telegram_push'
                   AND state IN ('QUEUED','TG_METADATA_SENDING','TG_METADATA_SENT','TG_MEDIA_UPLOADING')
                 ORDER BY created_at DESC, id DESC
                 LIMIT 1",
                params![tweet_row_id],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )
            .optional()?
        else {
            return Ok(());
        };
        let remaining_active: i64 = self.connection.query_row(
            "SELECT COUNT(*) FROM telegram_outbox
             WHERE tweet_id = ?1 AND state IN ('QUEUED','IN_FLIGHT','RETRY_WAIT')",
            params![tweet_row_id],
            |row| row.get(0),
        )?;
        if remaining_active > 0 {
            self.connection.execute(
                "UPDATE jobs SET updated_at = ?2 WHERE id = ?1",
                params![job_id, now],
            )?;
            return Ok(());
        }
        let recent_failure: Option<(Option<String>, Option<String>)> =
            if let Some((code, msg)) = failure {
                Some((code.map(str::to_owned), Some(msg.to_owned())))
            } else {
                self.connection
                    .query_row(
                        "SELECT CAST(last_error_code AS TEXT), last_error_message
                     FROM telegram_outbox
                     WHERE tweet_id = ?1
                       AND state IN ('FAILED_PERMANENT','UNKNOWN')
                       AND updated_at >= ?2
                     ORDER BY updated_at DESC, id DESC
                     LIMIT 1",
                        params![tweet_row_id, job_created_at],
                        |row| {
                            Ok((
                                row.get::<_, Option<String>>(0)?,
                                row.get::<_, Option<String>>(1)?,
                            ))
                        },
                    )
                    .optional()?
            };
        if let Some((err_code, err_msg)) = recent_failure {
            self.connection.execute(
                "UPDATE jobs
                 SET state = 'FAILED', last_error_code = ?2, last_error_message = ?3,
                     finished_at = ?4, updated_at = ?4
                 WHERE id = ?1",
                params![job_id, err_code, err_msg, now],
            )?;
        } else {
            self.connection.execute(
                "UPDATE jobs
                 SET state = 'COMPLETE', last_error_code = NULL, last_error_message = NULL,
                     finished_at = ?2, updated_at = ?2
                 WHERE id = ?1",
                params![job_id, now],
            )?;
        }
        Ok(())
    }

    /// List archived tweets whose local media has not yet been marked purged and
    /// for which every non-cancelled Telegram outbox entry in the given scope is
    /// durably `SENT` with a non-empty `telegram_message_id`.
    pub fn list_confirmed_unpurged_telegram_tweet_rows(
        &self,
        bot_identity: Option<&str>,
        chat_id: Option<&str>,
    ) -> Result<Vec<(i64, String, String)>, crate::StorageError> {
        let mut scope_sql = String::new();
        let mut params: Vec<rusqlite::types::Value> = Vec::new();
        if let Some(bot) = bot_identity.map(str::trim).filter(|v| !v.is_empty()) {
            scope_sql.push_str(" AND o.bot_identity = ?");
            params.push(rusqlite::types::Value::Text(bot.to_owned()));
        }
        if let Some(chat) = chat_id.map(str::trim).filter(|v| !v.is_empty()) {
            scope_sql.push_str(" AND o.chat_id = ?");
            params.push(rusqlite::types::Value::Text(chat.to_owned()));
        }
        let sql = format!(
            "SELECT o.tweet_id, o.bot_identity, o.chat_id
             FROM telegram_outbox o
             JOIN tweets t ON t.id = o.tweet_id
             WHERE o.tweet_id IS NOT NULL
               AND o.state != 'CANCELLED'
               AND t.local_media_purged_at IS NULL
               AND t.archived_at IS NOT NULL{scope_sql}
             GROUP BY o.tweet_id, o.bot_identity, o.chat_id
             HAVING COUNT(*) > 0
                AND COUNT(*) = SUM(CASE WHEN o.state = 'SENT' AND o.telegram_message_id IS NOT NULL AND o.telegram_message_id != '' THEN 1 ELSE 0 END)
             ORDER BY o.tweet_id ASC"
        );
        let mut stmt = self.connection.prepare(&sql)?;
        let rows = stmt
            .query_map(rusqlite::params_from_iter(params.iter()), |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }
}
