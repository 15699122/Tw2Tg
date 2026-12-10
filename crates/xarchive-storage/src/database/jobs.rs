use rusqlite::{OptionalExtension, params};

use crate::*;

use std::io;
use xarchive_core::{JobEvent, JobState, redact};

fn job_summary_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<JobSummary> {
    let state: String = row.get(3)?;
    let state = JobState::parse(&state).map_err(|_| {
        rusqlite::Error::FromSqlConversionFailure(
            3,
            rusqlite::types::Type::Text,
            Box::new(io::Error::new(
                io::ErrorKind::InvalidData,
                "unknown persisted job state",
            )),
        )
    })?;
    Ok(JobSummary {
        job_id: row.get(0)?,
        tweet_id: row.get(1)?,
        tweet_type: row.get(2)?,
        state,
        created_at: row.get(4)?,
        updated_at: row.get(5)?,
        last_error_code: row.get(6)?,
        last_error_message: row.get(7)?,
    })
}

const JOB_SUMMARY_COLUMNS: &str = "jobs.id, tweets.tweet_id, tweets.tweet_type, jobs.state, jobs.created_at, jobs.updated_at, jobs.last_error_code, jobs.last_error_message";

impl Database {
    pub fn job_metrics(&self) -> Result<JobMetrics, StorageError> {
        let (total, active, completed, failed): (i64, i64, i64, i64) = self.connection.query_row(
            "SELECT COUNT(*),\
                COALESCE(SUM(CASE WHEN state IN ('QUEUED','VALIDATING','METADATA_READY','TG_METADATA_SENDING','TG_METADATA_SENT','DOWNLOADING','DOWNLOADED','TG_MEDIA_UPLOADING') THEN 1 ELSE 0 END), 0),\
                COALESCE(SUM(CASE WHEN state = 'COMPLETE' THEN 1 ELSE 0 END), 0),\
                COALESCE(SUM(CASE WHEN state = 'FAILED' THEN 1 ELSE 0 END), 0)\
             FROM jobs",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )?;
        Ok(JobMetrics {
            total: total.max(0) as u64,
            active: active.max(0) as u64,
            completed: completed.max(0) as u64,
            failed: failed.max(0) as u64,
        })
    }

    pub fn save_archive_job_request(
        &self,
        job_id: &str,
        schema_version: u32,
        request_id: &str,
        request_json: &str,
        now: &str,
    ) -> Result<(), StorageError> {
        self.connection.execute(
            "INSERT INTO archive_job_requests (job_id, schema_version, request_json, request_id, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?5) ON CONFLICT(job_id) DO UPDATE SET schema_version = excluded.schema_version, request_json = excluded.request_json, request_id = excluded.request_id, updated_at = excluded.updated_at",
            params![job_id, schema_version, request_json, request_id, now],
        )?;
        Ok(())
    }

    pub fn archive_job_request(
        &self,
        job_id: &str,
    ) -> Result<Option<(u32, String, String)>, StorageError> {
        Ok(self
            .connection
            .query_row(
                "SELECT schema_version, request_id, request_json FROM archive_job_requests WHERE job_id = ?1",
                params![job_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?)
    }

    pub fn begin_archive_attempt(&mut self, job_id: &str, now: &str) -> Result<u32, StorageError> {
        let transaction = self.connection.transaction()?;
        let (state, current): (String, i64) = transaction.query_row(
            "SELECT state, attempt_count FROM jobs WHERE id = ?1",
            params![job_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        let state = JobState::parse(&state)
            .map_err(|_| StorageError::InvalidState("invalid persisted job state".into()))?;
        if state.is_terminal() {
            transaction.rollback()?;
            return Err(StorageError::InvalidState(
                "cannot begin an archive attempt for a terminal job".into(),
            ));
        }
        // PREPARED and COMMITTED journals own the job. COMMITTED may still
        // await the Desktop terminal transaction in DOWNLOADED state; neither
        // phase permits a fresh attempt. Check both journal generations.
        let v2_prepared: Option<String> = transaction
            .query_row(
                "SELECT phase FROM archive_recovery_v2 WHERE job_id = ?1 AND phase IN ('PREPARED','COMMITTED')",
                params![job_id],
                |row| row.get(0),
            )
            .optional()?;
        let v1_prepared: Option<String> = transaction
            .query_row(
                "SELECT phase FROM archive_recovery_journal WHERE job_id = ?1 AND phase IN ('PREPARED','COMMITTED')",
                params![job_id],
                |row| row.get(0),
            )
            .optional()?;
        if v2_prepared.is_some() || v1_prepared.is_some() {
            transaction.rollback()?;
            return Err(StorageError::InvalidState(
                "a prepared archive journal owns this job; recover it instead of starting a new attempt"
                    .into(),
            ));
        }
        if current < 0 {
            transaction.rollback()?;
            return Err(StorageError::InvalidState(
                "invalid persisted attempt count".into(),
            ));
        }
        let next = current
            .checked_add(1)
            .ok_or_else(|| StorageError::InvalidState("archive attempt count overflow".into()))?;
        if next > i64::from(u32::MAX) {
            transaction.rollback()?;
            return Err(StorageError::InvalidState(
                "archive attempt count overflow".into(),
            ));
        }
        transaction.execute(
            "UPDATE jobs SET attempt_count = ?1, updated_at = ?2 WHERE id = ?3",
            params![next, now, job_id],
        )?;
        transaction.commit()?;
        Ok(next as u32)
    }

    /// Atomically claim a queued archive job for one executor.
    ///
    /// The claim binds `(expected state, expected attempt)` to the next state
    /// inside one SQLite transaction: only a job still in `from` with the exact
    /// `expected_attempt` and no PREPARED journal in either generation may be
    /// claimed. Returns `true` when this caller won, `false` when the row moved
    /// under it. A PREPARED journal is an error, not a loss: retry must recover
    /// the durable attempt instead of claiming a new execution.
    pub fn claim_archive_job(
        &mut self,
        job_id: &str,
        expected_attempt: u32,
        from: JobState,
        to: JobState,
        now: &str,
    ) -> Result<bool, StorageError> {
        if from == to || !from.can_transition_to(to) {
            return Err(StorageError::InvalidTransition(
                from.transition_to(to)
                    .expect_err("invalid claim transition"),
            ));
        }
        let transaction = self.connection.transaction()?;
        let row: Option<(String, i64)> = transaction
            .query_row(
                "SELECT state, attempt_count FROM jobs WHERE id = ?1",
                params![job_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        let Some((state_text, current_attempt)) = row else {
            transaction.rollback()?;
            return Err(StorageError::InvalidState("archive job is missing".into()));
        };
        if current_attempt != i64::from(expected_attempt) {
            transaction.rollback()?;
            return Ok(false);
        }
        let current = JobState::parse(&state_text)
            .map_err(|_| StorageError::InvalidState("invalid persisted job state".into()))?;
        if current != from {
            transaction.rollback()?;
            return Ok(false);
        }
        if current.is_terminal() {
            transaction.rollback()?;
            return Ok(false);
        }
        let v2_prepared: Option<String> = transaction
            .query_row(
                "SELECT phase FROM archive_recovery_v2 WHERE job_id = ?1 AND phase IN ('PREPARED','COMMITTED')",
                params![job_id],
                |row| row.get(0),
            )
            .optional()?;
        let v1_prepared: Option<String> = transaction
            .query_row(
                "SELECT phase FROM archive_recovery_journal WHERE job_id = ?1 AND phase IN ('PREPARED','COMMITTED')",
                params![job_id],
                |row| row.get(0),
            )
            .optional()?;
        if v2_prepared.is_some() || v1_prepared.is_some() {
            transaction.rollback()?;
            return Err(StorageError::InvalidState(
                "a prepared archive journal owns this job; recover it instead of claiming a new execution"
                    .into(),
            ));
        }
        let changed = transaction.execute(
            "UPDATE jobs SET state = ?1, started_at = CASE WHEN ?1 = 'DOWNLOADING' AND started_at IS NULL THEN ?2 ELSE started_at END, finished_at = CASE WHEN ?1 IN ('COMPLETE','CANCELLED') THEN ?2 ELSE finished_at END, updated_at = ?2 WHERE id = ?3 AND attempt_count = ?4 AND state = ?5",
            params![to.as_str(), now, job_id, i64::from(expected_attempt), from.as_str()],
        )?;
        if changed != 1 {
            transaction.rollback()?;
            return Ok(false);
        }
        transaction.execute(
            "INSERT INTO events (job_id, event_type, previous_state, new_state, created_at) VALUES (?1, 'JOB_STATE_CHANGED', ?2, ?3, ?4)",
            params![job_id, from.as_str(), to.as_str(), now],
        )?;
        transaction.commit()?;
        Ok(true)
    }

    /// Atomically acquire the next execution attempt and its initial state.
    ///
    /// This is the durable admission boundary for a runner that has already
    /// accepted the work item. Queue/capacity admission must happen before this
    /// call. A losing dispatch leaves both attempt and state untouched.
    pub fn claim_archive_attempt(
        &mut self,
        job_id: &str,
        expected_attempt: u32,
        from: JobState,
        to: JobState,
        now: &str,
    ) -> Result<Option<u32>, StorageError> {
        if from == to || !from.can_transition_to(to) {
            return Err(StorageError::InvalidTransition(
                from.transition_to(to)
                    .expect_err("invalid claim transition"),
            ));
        }
        let transaction = self.connection.transaction()?;
        let row: Option<(String, i64)> = transaction
            .query_row(
                "SELECT state, attempt_count FROM jobs WHERE id = ?1",
                params![job_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        let Some((state_text, current_attempt)) = row else {
            transaction.rollback()?;
            return Err(StorageError::InvalidState("archive job is missing".into()));
        };
        if current_attempt < 0 || current_attempt > i64::from(u32::MAX) {
            transaction.rollback()?;
            return Err(StorageError::InvalidState(
                "invalid persisted attempt count".into(),
            ));
        }
        let current = JobState::parse(&state_text)
            .map_err(|_| StorageError::InvalidState("invalid persisted job state".into()))?;
        if current_attempt != i64::from(expected_attempt)
            || current != from
            || current.is_terminal()
        {
            transaction.rollback()?;
            return Ok(None);
        }
        let v2_prepared: Option<String> = transaction
            .query_row(
                "SELECT phase FROM archive_recovery_v2 WHERE job_id = ?1 AND phase IN ('PREPARED','COMMITTED')",
                params![job_id],
                |row| row.get(0),
            )
            .optional()?;
        let v1_prepared: Option<String> = transaction
            .query_row(
                "SELECT phase FROM archive_recovery_journal WHERE job_id = ?1 AND phase IN ('PREPARED','COMMITTED')",
                params![job_id],
                |row| row.get(0),
            )
            .optional()?;
        if v2_prepared.is_some() || v1_prepared.is_some() {
            transaction.rollback()?;
            return Err(StorageError::InvalidState(
                "a prepared archive journal owns this job; recover it instead of starting a new attempt".into(),
            ));
        }
        let next_attempt = expected_attempt
            .checked_add(1)
            .ok_or_else(|| StorageError::InvalidState("archive attempt count overflow".into()))?;
        let changed = transaction.execute(
            "UPDATE jobs SET attempt_count = ?1, state = ?2, started_at = CASE WHEN ?2 = 'DOWNLOADING' AND started_at IS NULL THEN ?3 ELSE started_at END, updated_at = ?3 WHERE id = ?4 AND attempt_count = ?5 AND state = ?6",
            params![i64::from(next_attempt), to.as_str(), now, job_id, i64::from(expected_attempt), from.as_str()],
        )?;
        if changed != 1 {
            transaction.rollback()?;
            return Ok(None);
        }
        transaction.execute(
            "INSERT INTO events (job_id, event_type, previous_state, new_state, created_at) VALUES (?1, 'JOB_STATE_CHANGED', ?2, ?3, ?4)",
            params![job_id, current.as_str(), to.as_str(), now],
        )?;
        transaction.commit()?;
        Ok(Some(next_attempt))
    }

    /// Retire a drained InternalV1 `DOWNLOADING` attempt and atomically reserve
    /// its immediate successor without changing the Job state.
    ///
    /// The caller must hold the Job and destination scopes and must have
    /// completed adapter-owned predecessor drain before calling this method.
    /// The compare-and-set rechecks the durable predecessor, contract, state,
    /// and absence of either recovery journal in the same write transaction.
    /// This deliberately is not a general retry/claim API.
    pub fn claim_internal_v1_successor(
        &mut self,
        job_id: &str,
        expected_predecessor_attempt: u32,
        now: &str,
    ) -> Result<Option<u32>, StorageError> {
        let transaction = self.connection.transaction()?;
        let job: Option<(Option<i64>, String, i64)> = transaction
            .query_row(
                "SELECT recovery_contract_version, state, attempt_count FROM jobs WHERE id = ?1",
                params![job_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?;
        let Some((contract, state_text, current_attempt)) = job else {
            transaction.rollback()?;
            return Err(StorageError::InvalidState(
                "InternalV1 successor job is missing".into(),
            ));
        };
        if current_attempt < 0 || current_attempt > i64::from(u32::MAX) {
            transaction.rollback()?;
            return Err(StorageError::InvalidState(
                "invalid persisted attempt count".into(),
            ));
        }
        let state = JobState::parse(&state_text)
            .map_err(|_| StorageError::InvalidState("invalid persisted job state".into()))?;
        if contract != Some(1)
            || state != JobState::Downloading
            || current_attempt != i64::from(expected_predecessor_attempt)
        {
            transaction.rollback()?;
            return Ok(None);
        }
        let v1_journal: Option<i64> = transaction
            .query_row(
                "SELECT 1 FROM archive_recovery_journal WHERE job_id = ?1 LIMIT 1",
                params![job_id],
                |row| row.get(0),
            )
            .optional()?;
        let v2_journal: Option<i64> = transaction
            .query_row(
                "SELECT 1 FROM archive_recovery_v2 WHERE job_id = ?1 LIMIT 1",
                params![job_id],
                |row| row.get(0),
            )
            .optional()?;
        let any_recovery_journal: Option<i64> = transaction
            .query_row(
                "SELECT 1 FROM archive_recovery_v2 WHERE job_id = ?1 UNION ALL SELECT 1 FROM archive_recovery_v2_candidate WHERE job_id = ?1 LIMIT 1",
                params![job_id],
                |row| row.get(0),
            )
            .optional()?;
        if v1_journal.is_some() || v2_journal.is_some() || any_recovery_journal.is_some() {
            transaction.rollback()?;
            return Ok(None);
        }
        let Some(successor_attempt) = expected_predecessor_attempt.checked_add(1) else {
            transaction.rollback()?;
            return Err(StorageError::InvalidState(
                "archive attempt count overflow".into(),
            ));
        };
        let changed = transaction.execute(
            "UPDATE jobs SET attempt_count = ?1, updated_at = ?2 WHERE id = ?3 AND recovery_contract_version = 1 AND state = 'DOWNLOADING' AND attempt_count = ?4",
            params![
                i64::from(successor_attempt),
                now,
                job_id,
                i64::from(expected_predecessor_attempt)
            ],
        )?;
        if changed != 1 {
            transaction.rollback()?;
            return Ok(None);
        }
        transaction.commit()?;
        Ok(Some(successor_attempt))
    }

    pub fn archive_attempt(&self, job_id: &str) -> Result<u32, StorageError> {
        let value: i64 = self.connection.query_row(
            "SELECT attempt_count FROM jobs WHERE id = ?1",
            params![job_id],
            |row| row.get(0),
        )?;
        Ok(value.clamp(0, i64::from(u32::MAX)) as u32)
    }

    pub fn persist_state_if_attempt(
        &mut self,
        job_id: &str,
        attempt: u32,
        expected: JobState,
        next: JobState,
        now: &str,
    ) -> Result<bool, StorageError> {
        if !expected.can_transition_to(next) {
            return Err(StorageError::InvalidTransition(
                expected
                    .transition_to(next)
                    .expect_err("invalid transition"),
            ));
        }
        let transaction = self.connection.transaction()?;
        let changed = transaction.execute(
            "UPDATE jobs SET state = ?1, started_at = CASE WHEN ?1 = 'DOWNLOADING' AND started_at IS NULL THEN ?2 ELSE started_at END, finished_at = CASE WHEN ?1 IN ('COMPLETE','CANCELLED') THEN ?2 ELSE finished_at END, updated_at = ?2 WHERE id = ?3 AND attempt_count = ?4 AND state = ?5",
            params![next.as_str(), now, job_id, attempt, expected.as_str()],
        )?;
        if changed == 1 {
            transaction.execute(
                "INSERT INTO events (job_id, event_type, previous_state, new_state, created_at) VALUES (?1, 'JOB_STATE_CHANGED', ?2, ?3, ?4)",
                params![job_id, expected.as_str(), next.as_str(), now],
            )?;
            transaction.commit()?;
            Ok(true)
        } else {
            transaction.rollback()?;
            Ok(false)
        }
    }

    /// Atomically complete a job: transition `Downloaded` -> `Complete`,
    /// record `DownloadCompleted` and `Completed` events, all fenced by
    /// `attempt`. Returns `Ok(true)` when the transition was applied,
    /// `Ok(false)` when the job is already `Complete` (idempotent no-op).
    /// Returns `Err` when the job is in a state other than `Downloaded` or
    /// `Complete`, or when the attempt no longer owns the job.
    pub fn complete_terminal_for_attempt(
        &mut self,
        job_id: &str,
        attempt: u32,
        archive_directory: &str,
        files_copied: u32,
        now: &str,
    ) -> Result<bool, StorageError> {
        let current = self.job_state(job_id)?;
        if current == JobState::Complete {
            return Ok(false);
        }
        if current != JobState::Downloaded {
            return Err(StorageError::InvalidState(format!(
                "cannot complete job {job_id} in state {current:?}; expected Downloaded or Complete"
            )));
        }

        let transaction = self.connection.transaction()?;
        let changed = transaction.execute(
            "UPDATE jobs SET state = 'COMPLETE', finished_at = ?1, updated_at = ?1 WHERE id = ?2 AND attempt_count = ?3 AND state = 'DOWNLOADED'",
            params![now, job_id, attempt],
        )?;
        if changed != 1 {
            transaction.rollback()?;
            return Ok(false);
        }

        // JOB_STATE_CHANGED: Downloaded -> Complete
        transaction.execute(
            "INSERT INTO events (job_id, event_type, previous_state, new_state, created_at) VALUES (?1, 'JOB_STATE_CHANGED', 'DOWNLOADED', 'COMPLETE', ?2)",
            params![job_id, now],
        )?;

        // DOWNLOAD_COMPLETED event
        let download_payload = serde_json::to_string(&JobEvent::DownloadCompleted { files_copied })
            .map_err(StorageError::Json)?;
        transaction.execute(
            "INSERT INTO events (job_id, event_type, payload_json, created_at) SELECT ?1, 'DOWNLOAD_COMPLETED', ?2, ?3 WHERE NOT EXISTS (SELECT 1 FROM archive_recovery_v2 WHERE job_id = ?1 AND attempt_count = ?4 AND phase = 'COMMITTED') OR NOT EXISTS (SELECT 1 FROM events WHERE job_id = ?1 AND event_type = 'DOWNLOAD_COMPLETED')",
            params![job_id, download_payload, now, attempt],
        )?;

        // JOB_COMPLETED event
        let completed_payload = serde_json::to_string(&JobEvent::Completed {
            archive_directory: archive_directory.to_owned(),
        })
        .map_err(StorageError::Json)?;
        transaction.execute(
            "INSERT INTO events (job_id, event_type, payload_json, created_at) VALUES (?1, 'JOB_COMPLETED', ?2, ?3)",
            params![job_id, completed_payload, now],
        )?;

        transaction.commit()?;
        Ok(true)
    }

    pub fn create_archive_job(
        &self,
        job_id: &str,
        tweet_row_id: i64,
        now: &str,
    ) -> Result<bool, StorageError> {
        let existing: Option<String> = self.connection.query_row(
            "SELECT id FROM jobs WHERE tweet_id = ?1 AND job_type = 'archive' AND state IN ('QUEUED','VALIDATING','METADATA_READY','TG_METADATA_SENDING','TG_METADATA_SENT','DOWNLOADING','DOWNLOADED','TG_MEDIA_UPLOADING') LIMIT 1",
            params![tweet_row_id],
            |row| row.get(0),
        ).optional()?;
        if existing.is_some() {
            return Ok(false);
        }
        self.connection.execute(
            "INSERT INTO jobs (id, tweet_id, job_type, state, created_at, updated_at) VALUES (?1, ?2, 'archive', 'QUEUED', ?3, ?3)",
            params![job_id, tweet_row_id, now],
        )?;
        Ok(true)
    }

    /// Create the Job and its immutable execution request in one SQLite write
    /// transaction. Reused active Jobs retain the original persisted request.
    pub fn create_archive_job_with_request(
        &self,
        job_id: &str,
        tweet_row_id: i64,
        schema_version: u32,
        request_id: &str,
        request_json: &str,
        now: &str,
    ) -> Result<bool, StorageError> {
        self.create_archive_job_with_request_contract(
            job_id,
            tweet_row_id,
            schema_version,
            request_id,
            request_json,
            None,
            now,
        )
    }

    /// Create an archive Job, optionally carrying a recovery contract.
    ///
    /// The parameter count is above clippy's default threshold because each
    /// value is a distinct durable fact rather than a group that can be
    /// bundled without changing this shared Storage signature. Reducing it
    /// would be a shared-API change requiring its own reviewed batch, so it is
    /// scoped here rather than refactored as a drive-by.
    #[allow(clippy::too_many_arguments)]
    pub fn create_archive_job_with_optional_recovery_contract(
        &self,
        job_id: &str,
        tweet_row_id: i64,
        schema_version: u32,
        request_id: &str,
        request_json: &str,
        recovery_contract: Option<ArchiveRecoveryContract>,
        now: &str,
    ) -> Result<bool, StorageError> {
        self.create_archive_job_with_request_contract(
            job_id,
            tweet_row_id,
            schema_version,
            request_id,
            request_json,
            recovery_contract.map(ArchiveRecoveryContract::version),
            now,
        )
    }

    /// The single transaction behind every archive-Job creation entry point.
    ///
    /// See [`Self::create_archive_job_with_optional_recovery_contract`] for why
    /// the argument count is allowed rather than refactored: this is a shared
    /// Storage signature whose shape is part of the persistence contract.
    #[allow(clippy::too_many_arguments)]
    fn create_archive_job_with_request_contract(
        &self,
        job_id: &str,
        tweet_row_id: i64,
        schema_version: u32,
        request_id: &str,
        request_json: &str,
        recovery_contract_version: Option<i64>,
        now: &str,
    ) -> Result<bool, StorageError> {
        let transaction = self.connection.unchecked_transaction()?;
        let existing: Option<String> = transaction
            .query_row(
                "SELECT id FROM jobs WHERE tweet_id = ?1 AND job_type = 'archive' AND state IN ('QUEUED','VALIDATING','METADATA_READY','TG_METADATA_SENDING','TG_METADATA_SENT','DOWNLOADING','DOWNLOADED','TG_MEDIA_UPLOADING') LIMIT 1",
                params![tweet_row_id],
                |row| row.get(0),
            )
            .optional()?;
        if existing.is_some() {
            transaction.rollback()?;
            return Ok(false);
        }
        transaction.execute(
            "INSERT INTO jobs (id, tweet_id, job_type, state, created_at, updated_at, recovery_contract_version) VALUES (?1, ?2, 'archive', 'QUEUED', ?3, ?3, ?4)",
            params![job_id, tweet_row_id, now, recovery_contract_version],
        )?;
        transaction.execute(
            "INSERT INTO archive_job_requests (job_id, schema_version, request_json, request_id, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
            params![job_id, schema_version, request_json, request_id, now],
        )?;
        transaction.commit()?;
        Ok(true)
    }

    pub fn active_archive_job_for_tweet(
        &self,
        tweet_id: &str,
    ) -> Result<Option<JobSummary>, StorageError> {
        Ok(self
            .connection
            .query_row(
                &format!(
                    "SELECT {JOB_SUMMARY_COLUMNS} FROM jobs JOIN tweets ON tweets.id = jobs.tweet_id WHERE tweets.tweet_id = ?1 AND jobs.job_type = 'archive' AND jobs.state IN ('QUEUED','VALIDATING','METADATA_READY','TG_METADATA_SENDING','TG_METADATA_SENT','DOWNLOADING','DOWNLOADED','TG_MEDIA_UPLOADING') ORDER BY jobs.created_at, jobs.id LIMIT 1"
                ),
                params![tweet_id],
                job_summary_from_row,
            )
            .optional()?)
    }

    pub fn job_state(&self, job_id: &str) -> Result<JobState, StorageError> {
        let value: String = self.connection.query_row(
            "SELECT state FROM jobs WHERE id = ?1",
            params![job_id],
            |row| row.get(0),
        )?;
        JobState::parse(&value).map_err(|_| StorageError::InvalidState(value))
    }

    /// Optional job state used by the batch dispatcher's reconciliation pass;
    /// a missing Job row is reported as `None` instead of a query error.
    pub fn job_state_optional(&self, job_id: &str) -> Result<Option<JobState>, StorageError> {
        let value: Option<String> = self
            .connection
            .query_row(
                "SELECT state FROM jobs WHERE id = ?1",
                params![job_id],
                |row| row.get(0),
            )
            .optional()?;
        value
            .map(|value| JobState::parse(&value).map_err(|_| StorageError::InvalidState(value)))
            .transpose()
    }

    pub fn job_summary(&self, job_id: &str) -> Result<Option<JobSummary>, StorageError> {
        Ok(self
            .connection
            .query_row(
                &format!(
                    "SELECT {JOB_SUMMARY_COLUMNS} FROM jobs JOIN tweets ON tweets.id = jobs.tweet_id WHERE jobs.id = ?1"
                ),
                params![job_id],
                job_summary_from_row,
            )
            .optional()?)
    }

    pub fn active_job_for_tweet(&self, tweet_id: &str) -> Result<Option<JobSummary>, StorageError> {
        Ok(self
            .connection
            .query_row(
                &format!(
                    "SELECT {JOB_SUMMARY_COLUMNS} FROM jobs JOIN tweets ON tweets.id = jobs.tweet_id WHERE tweets.tweet_id = ?1 AND jobs.state IN ('QUEUED','VALIDATING','METADATA_READY','TG_METADATA_SENDING','TG_METADATA_SENT','DOWNLOADING','DOWNLOADED','TG_MEDIA_UPLOADING') ORDER BY jobs.updated_at DESC, jobs.id DESC LIMIT 1"
                ),
                params![tweet_id],
                job_summary_from_row,
            )
            .optional()?)
    }

    pub fn reusable_archive_job_for_tweet(
        &self,
        tweet_id: &str,
    ) -> Result<Option<JobSummary>, StorageError> {
        Ok(self
            .connection
            .query_row(
                &format!(
                    "SELECT {JOB_SUMMARY_COLUMNS} FROM jobs JOIN tweets ON tweets.id = jobs.tweet_id WHERE tweets.tweet_id = ?1 AND jobs.job_type = 'archive' AND jobs.state IN ('QUEUED','VALIDATING','METADATA_READY','TG_METADATA_SENDING','TG_METADATA_SENT','DOWNLOADING','DOWNLOADED','TG_MEDIA_UPLOADING','COMPLETE') ORDER BY CASE WHEN jobs.state = 'COMPLETE' THEN 0 ELSE 1 END, jobs.updated_at DESC, jobs.id DESC LIMIT 1"
                ),
                params![tweet_id],
                job_summary_from_row,
            )
            .optional()?)
    }

    pub fn latest_job_for_tweet(&self, tweet_id: &str) -> Result<Option<JobSummary>, StorageError> {
        Ok(self
            .connection
            .query_row(
                &format!(
                    "SELECT {JOB_SUMMARY_COLUMNS} FROM jobs JOIN tweets ON tweets.id = jobs.tweet_id WHERE tweets.tweet_id = ?1 ORDER BY jobs.updated_at DESC, jobs.id DESC LIMIT 1"
                ),
                params![tweet_id],
                job_summary_from_row,
            )
            .optional()?)
    }

    pub fn list_recovery_candidate_jobs(&self) -> Result<Vec<JobSummary>, StorageError> {
        let mut statement = self.connection.prepare(&format!(
            "SELECT {JOB_SUMMARY_COLUMNS} FROM jobs JOIN tweets ON tweets.id = jobs.tweet_id WHERE jobs.state IN ('QUEUED','VALIDATING','METADATA_READY','TG_METADATA_SENDING','TG_METADATA_SENT','DOWNLOADING','DOWNLOADED','TG_MEDIA_UPLOADING','INTERRUPTED') ORDER BY jobs.updated_at DESC, jobs.id DESC"
        ))?;
        let rows = statement.query_map([], job_summary_from_row)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn list_recent_jobs(&self, limit: u32) -> Result<Vec<JobSummary>, StorageError> {
        let limit = i64::from(limit.clamp(1, 100));
        let mut statement = self.connection.prepare(&format!(
            "SELECT {JOB_SUMMARY_COLUMNS} FROM jobs JOIN tweets ON tweets.id = jobs.tweet_id ORDER BY jobs.updated_at DESC, jobs.id DESC LIMIT ?1"
        ))?;
        let rows = statement.query_map(params![limit], job_summary_from_row)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn list_jobs_page(&self, offset: u32, limit: u32) -> Result<PagedJobs, StorageError> {
        let limit = i64::from(limit.clamp(1, 100));
        let offset = i64::from(offset);
        let total: i64 = self
            .connection
            .query_row("SELECT COUNT(*) FROM jobs", [], |row| row.get(0))?;
        let mut statement = self.connection.prepare(&format!(
            "SELECT {JOB_SUMMARY_COLUMNS} FROM jobs JOIN tweets ON tweets.id = jobs.tweet_id ORDER BY jobs.created_at DESC, jobs.id DESC LIMIT ?1 OFFSET ?2"
        ))?;
        let rows = statement.query_map(params![limit, offset], job_summary_from_row)?;
        Ok(PagedJobs {
            jobs: rows.collect::<Result<Vec<_>, _>>()?,
            total: total.max(0) as u64,
            offset: offset.clamp(0, u32::MAX as i64) as u32,
            limit: limit as u32,
        })
    }

    /// Return the zero-based position of a job in `list_jobs_page` ordering.
    ///
    /// The count and target lookup share one SQL statement so both observe one
    /// SQLite statement snapshot, even while another connection inserts jobs.
    pub fn job_history_index(&self, job_id: &str) -> Result<Option<u32>, StorageError> {
        let index: Option<i64> = self
            .connection
            .query_row(
                "SELECT (SELECT COUNT(*) FROM jobs AS preceding WHERE preceding.created_at > target.created_at OR (preceding.created_at = target.created_at AND preceding.id > target.id)) FROM jobs AS target WHERE target.id = ?1",
                params![job_id],
                |row| row.get(0),
            )
            .optional()?;
        Ok(index.map(|value| value.clamp(0, i64::from(u32::MAX)) as u32))
    }

    pub fn job_download_metrics(
        &self,
        job_id: &str,
    ) -> Result<Option<JobDownloadMetrics>, StorageError> {
        Ok(self.connection.query_row(
            "SELECT job_id, backend, download_started_at, download_finished_at, task_finished_at, downloaded_bytes, download_duration_ms, attempt_count FROM download_task_metrics WHERE job_id = ?1",
            params![job_id],
            |row| Ok(JobDownloadMetrics {
                job_id: row.get(0)?, backend: row.get(1)?,
                download_started_at: row.get(2)?, download_finished_at: row.get(3)?,
                task_finished_at: row.get(4)?, downloaded_bytes: row.get::<_, Option<i64>>(5)?.map(|n| n.max(0) as u64),
                download_duration_ms: row.get::<_, Option<i64>>(6)?.map(|n| n.max(0) as u64),
                attempt_count: row.get::<_, i64>(7)?.clamp(0, u32::MAX as i64) as u32,
            }),
        ).optional()?)
    }

    pub fn record_download_metrics(
        &self,
        metrics: &JobDownloadMetrics,
        updated_at: &str,
    ) -> Result<(), StorageError> {
        self.connection.execute(
            "INSERT INTO download_task_metrics (job_id, backend, download_started_at, download_finished_at, task_finished_at, downloaded_bytes, download_duration_ms, attempt_count, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9) ON CONFLICT(job_id) DO UPDATE SET backend=excluded.backend, download_started_at=excluded.download_started_at, download_finished_at=excluded.download_finished_at, task_finished_at=excluded.task_finished_at, downloaded_bytes=excluded.downloaded_bytes, download_duration_ms=excluded.download_duration_ms, attempt_count=excluded.attempt_count, updated_at=excluded.updated_at WHERE excluded.attempt_count >= download_task_metrics.attempt_count",
            params![metrics.job_id, metrics.backend, metrics.download_started_at, metrics.download_finished_at, metrics.task_finished_at, metrics.downloaded_bytes.map(|v| v.min(i64::MAX as u64) as i64), metrics.download_duration_ms.map(|v| v.min(i64::MAX as u64) as i64), metrics.attempt_count, updated_at],
        )?;
        Ok(())
    }

    pub fn transition_job(
        &mut self,
        job_id: &str,
        next: JobState,
        now: &str,
    ) -> Result<(), StorageError> {
        let current = self.job_state(job_id)?;
        current
            .transition_to(next)
            .map_err(StorageError::InvalidTransition)?;
        let transaction = self.connection.transaction()?;
        transaction.execute(
            "UPDATE jobs SET state = ?1, started_at = CASE WHEN ?1 = 'DOWNLOADING' AND started_at IS NULL THEN ?2 ELSE started_at END, finished_at = CASE WHEN ?1 IN ('COMPLETE','CANCELLED') THEN ?2 ELSE finished_at END, updated_at = ?2 WHERE id = ?3",
            params![next.as_str(), now, job_id],
        )?;
        transaction.execute(
            "INSERT INTO events (job_id, event_type, previous_state, new_state, created_at) VALUES (?1, 'JOB_STATE_CHANGED', ?2, ?3, ?4)",
            params![job_id, current.as_str(), next.as_str(), now],
        )?;
        transaction.commit()?;
        Ok(())
    }

    /// Persist a classified job failure while preserving the normal state
    /// transition rules. A newly-created job first enters `VALIDATING`, so a
    /// failed extraction can be retried without creating a second active job.
    pub fn fail_job(
        &mut self,
        job_id: &str,
        next: JobState,
        error_code: &str,
        error_message: &str,
        now: &str,
    ) -> Result<(), StorageError> {
        if !matches!(next, JobState::AuthRequired | JobState::Failed) {
            return Err(StorageError::InvalidState(format!(
                "job failure must use AUTH_REQUIRED or FAILED, got {}",
                next.as_str()
            )));
        }
        if self.job_state(job_id)? == JobState::Queued {
            self.transition_job(job_id, JobState::Validating, now)?;
        }
        if self.job_state(job_id)? != next {
            self.transition_job(job_id, next, now)?;
        }
        let error_message = redact(error_message, &[]);
        self.connection.execute(
            "UPDATE jobs SET last_error_code = ?1, last_error_message = ?2, updated_at = ?3 WHERE id = ?4",
            params![error_code, error_message, now, job_id],
        )?;
        Ok(())
    }

    pub fn count_job_events(&self, job_id: &str) -> Result<i64, StorageError> {
        Ok(self.connection.query_row(
            "SELECT COUNT(*) FROM events WHERE job_id = ?1",
            params![job_id],
            |row| row.get(0),
        )?)
    }

    pub fn record_event(
        &self,
        job_id: &str,
        event: &JobEvent,
        now: &str,
    ) -> Result<(), StorageError> {
        let event_type = event.event_type();
        let payload_json = serde_json::to_string(event).map_err(StorageError::Json)?;
        self.connection.execute(
            "INSERT INTO events (job_id, event_type, payload_json, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![job_id, event_type, payload_json, now],
        )?;
        Ok(())
    }

    pub fn list_events_for_job(
        &self,
        job_id: &str,
        limit: u32,
    ) -> Result<Vec<JobEventRecord>, StorageError> {
        let limit = i64::from(limit.clamp(1, 100));
        let mut statement = self.connection.prepare(
            "SELECT event_type, payload_json, created_at FROM events WHERE job_id = ?1 ORDER BY created_at DESC, id DESC LIMIT ?2",
        )?;
        let rows = statement.query_map(params![job_id, limit], |row| {
            Ok(JobEventRecord {
                event_type: row.get(0)?,
                payload_json: row.get(1)?,
                created_at: row.get(2)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    /// Permanently delete terminal job records (`COMPLETE`, `FAILED`, `CANCELLED`,
    /// `INTERRUPTED`, `AUTH_REQUIRED`) while preserving any in-flight/active jobs.
    pub fn clear_terminal_jobs(&mut self) -> Result<u64, StorageError> {
        let tx = self.connection.transaction()?;
        tx.execute(
            "UPDATE batch_candidates SET job_id = NULL WHERE job_id IN (
                SELECT id FROM jobs
                WHERE state IN ('COMPLETE', 'FAILED', 'CANCELLED', 'INTERRUPTED', 'AUTH_REQUIRED')
            )",
            [],
        )?;
        tx.execute(
            "DELETE FROM events WHERE job_id IN (
                SELECT id FROM jobs
                WHERE state IN ('COMPLETE', 'FAILED', 'CANCELLED', 'INTERRUPTED', 'AUTH_REQUIRED')
            )",
            [],
        )?;
        let deleted = tx.execute(
            "DELETE FROM jobs
             WHERE state IN ('COMPLETE', 'FAILED', 'CANCELLED', 'INTERRUPTED', 'AUTH_REQUIRED')",
            [],
        )?;
        tx.commit()?;
        Ok(deleted as u64)
    }

    /// Mark a stalled non-terminal job (such as a `recovery refused` orphan) as
    /// `INTERRUPTED` so it no longer stays stuck as downloading and can be cleared.
    pub fn mark_orphan_job_interrupted(
        &mut self,
        job_id: &str,
        now: &str,
    ) -> Result<bool, StorageError> {
        let updated = self.connection.execute(
            "UPDATE jobs
             SET state = 'INTERRUPTED',
                 last_error_code = COALESCE(last_error_code, 'ORPHAN_INTERRUPTED'),
                 last_error_message = COALESCE(last_error_message, 'marked interrupted by user after recovery refusal'),
                 updated_at = ?2
             WHERE id = ?1
               AND state NOT IN ('COMPLETE', 'FAILED', 'CANCELLED', 'INTERRUPTED', 'AUTH_REQUIRED')",
            params![job_id, now],
        )?;
        Ok(updated > 0)
    }
}

#[cfg(test)]
mod clear_tests {
    use super::*;

    #[test]
    fn clear_terminal_jobs_deletes_finished_jobs_and_keeps_active_jobs() {
        let mut db = Database::open_in_memory().expect("open in-memory db");
        let tweet1 = db
            .insert_tweet(
                "9001",
                "https://x.com/u/status/9001",
                "post",
                "done",
                "2026-12-01T00:00:00Z",
            )
            .unwrap();
        let tweet2 = db
            .insert_tweet(
                "9002",
                "https://x.com/u/status/9002",
                "post",
                "active",
                "2026-12-02T00:00:00Z",
            )
            .unwrap();
        db.create_archive_job("job-done-1", tweet1, "2026-12-01T00:00:00Z")
            .unwrap();
        db.fail_job(
            "job-done-1",
            xarchive_core::JobState::Failed,
            "ERR",
            "failed",
            "2026-12-01T00:01:00Z",
        )
        .unwrap();
        db.create_archive_job("job-active-1", tweet2, "2026-12-02T00:00:00Z")
            .unwrap();

        let deleted = db.clear_terminal_jobs().unwrap();
        assert_eq!(deleted, 1);
        assert!(db.job_summary("job-done-1").unwrap().is_none());
        assert!(db.job_summary("job-active-1").unwrap().is_some());
    }

    #[test]
    fn mark_orphan_job_interrupted_transitions_active_job_and_ignores_terminal_job() {
        let mut db = Database::open_in_memory().expect("open in-memory db");
        let tweet1 = db
            .insert_tweet(
                "9003",
                "https://x.com/u/status/9003",
                "post",
                "orphan",
                "2026-12-03T00:00:00Z",
            )
            .unwrap();
        db.create_archive_job("job-orphan-1", tweet1, "2026-12-03T00:00:00Z")
            .unwrap();
        db.transition_job(
            "job-orphan-1",
            xarchive_core::JobState::Validating,
            "2026-12-03T00:00:05Z",
        )
        .unwrap();

        let changed = db
            .mark_orphan_job_interrupted("job-orphan-1", "2026-12-03T00:01:00Z")
            .unwrap();
        assert!(changed);
        let summary = db.job_summary("job-orphan-1").unwrap().unwrap();
        assert_eq!(summary.state, xarchive_core::JobState::Interrupted);
        assert_eq!(
            summary.last_error_code.as_deref(),
            Some("ORPHAN_INTERRUPTED")
        );

        let changed_again = db
            .mark_orphan_job_interrupted("job-orphan-1", "2026-12-03T00:02:00Z")
            .unwrap();
        assert!(!changed_again);
    }
}
