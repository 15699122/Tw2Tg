//! Lightweight aggregate and outbox coordination queries for Batch 3
//! reconciliation overview and retry-queue injection.

use std::collections::HashMap;

use rusqlite::{OptionalExtension, params};
use xarchive_core::ISSUE_TYPE_MISSING_LOCAL;
use xarchive_telegram::{NewOutboxEntry, TelegramOutboxStore};

use crate::{Database, StorageError};

impl Database {
    /// Count tweets still flagged with `legacy_unverified_tg = 1`.
    pub fn count_legacy_unverified_tg_tweets(&self) -> Result<i64, StorageError> {
        let count: i64 = self.connection.query_row(
            "SELECT COUNT(*) FROM tweets WHERE legacy_unverified_tg = 1",
            [],
            |row| row.get(0),
        )?;
        Ok(count)
    }

    /// Aggregate `missing_local` issue counts per `run_id` from `reconcile_issues`
    /// without altering the `0023` `reconcile_runs` schema.
    pub fn count_reconcile_missing_local_by_run(
        &self,
        run_ids: &[i64],
    ) -> Result<HashMap<i64, i64>, StorageError> {
        let mut counts = HashMap::new();
        if run_ids.is_empty() {
            return Ok(counts);
        }
        let mut stmt = self.connection.prepare(
            "SELECT COUNT(*)
             FROM reconcile_issues
             WHERE run_id = ?1 AND issue_type = ?2",
        )?;
        for &run_id in run_ids {
            let count: i64 =
                stmt.query_row(params![run_id, ISSUE_TYPE_MISSING_LOCAL], |row| row.get(0))?;
            counts.insert(run_id, count);
        }
        Ok(counts)
    }

    /// Return non-terminal (`QUEUED`, `RETRY_WAIT`, `IN_FLIGHT`) outbox row IDs
    /// already pending for `(bot_identity, chat_id, tweet_row_id)` so repeated
    /// retry clicks reuse existing queued tasks instead of duplicating them.
    pub fn list_active_outbox_ids_for_tweet(
        &self,
        bot_identity: &str,
        chat_id: &str,
        tweet_row_id: i64,
    ) -> Result<Vec<i64>, StorageError> {
        let mut stmt = self.connection.prepare(
            "SELECT id
             FROM telegram_outbox
             WHERE bot_identity = ?1
               AND chat_id = ?2
               AND tweet_id = ?3
               AND state IN ('QUEUED', 'RETRY_WAIT', 'IN_FLIGHT')
             ORDER BY id ASC",
        )?;
        let rows = stmt.query_map(params![bot_identity, chat_id, tweet_row_id], |row| {
            row.get::<_, i64>(0)
        })?;
        let mut ids = Vec::new();
        for row in rows {
            ids.push(row?);
        }
        Ok(ids)
    }

    /// Return the latest active Telegram 429 / FloodWait cooldown timestamp
    /// (`next_retry_at > now`) in `telegram_outbox`, if any.
    pub fn active_telegram_rate_limit_resume_at(
        &self,
        now: &str,
    ) -> Result<Option<String>, StorageError> {
        let resume_at = self
            .connection
            .query_row(
                "SELECT MAX(next_retry_at)
                 FROM telegram_outbox
                 WHERE state = 'RETRY_WAIT'
                   AND last_error_code = 429
                   AND next_retry_at IS NOT NULL
                   AND next_retry_at > ?1",
                params![now],
                |row| row.get::<_, Option<String>>(0),
            )
            .optional()?
            .flatten();
        Ok(resume_at)
    }

    /// Atomically enqueue Telegram outbox entries, authorize them under the
    /// active credential generation (if any), and optionally place them in
    /// `RETRY_WAIT` until `defer_until` so they never bypass an active 429
    /// rate-limit cooldown.
    pub fn enqueue_authorized_outbox_entries(
        &self,
        entries: Vec<NewOutboxEntry>,
        defer_until: Option<&str>,
        now: &str,
    ) -> Result<Vec<i64>, StorageError> {
        let tx = self.connection.unchecked_transaction()?;
        let mut ids = Vec::with_capacity(entries.len());
        for entry in entries {
            let bot_identity = entry.bot_identity.clone();
            let id = self
                .enqueue_outbox(entry)
                .map_err(|error| StorageError::InvalidState(error.to_string()))?;
            if let Some(resume_at) = defer_until {
                self.connection.execute(
                    "UPDATE telegram_outbox
                     SET state = 'RETRY_WAIT',
                         next_retry_at = ?2,
                         updated_at = ?3
                     WHERE id = ?1 AND state = 'QUEUED'",
                    params![id, resume_at, now],
                )?;
            }
            self.connection.execute(
                "INSERT OR IGNORE INTO telegram_resume_authorizations(generation, outbox_id, granted_at)
                 SELECT generation, ?1, ?2
                 FROM telegram_credential_generations
                 WHERE status = 'ACTIVE' AND bot_identity = ?3",
                params![id, now, bot_identity],
            )?;
            ids.push(id);
        }
        tx.commit()?;
        Ok(ids)
    }

    /// Grant active-generation resume authorization to existing outbox rows
    /// (for example, rows enqueued by older versions before manual backfill
    /// granted `telegram_resume_authorizations`).
    pub fn authorize_outbox_ids(
        &self,
        bot_identity: &str,
        outbox_ids: &[i64],
        now: &str,
    ) -> Result<usize, StorageError> {
        let mut granted = 0usize;
        for &id in outbox_ids {
            let changed = self.connection.execute(
                "INSERT OR IGNORE INTO telegram_resume_authorizations(generation, outbox_id, granted_at)
                 SELECT generation, ?1, ?2
                 FROM telegram_credential_generations
                 WHERE status = 'ACTIVE' AND bot_identity = ?3",
                params![id, now, bot_identity],
            )?;
            granted += changed;
        }
        Ok(granted)
    }
}
