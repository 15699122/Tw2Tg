use rusqlite::params;

use crate::{Database, StorageError};

impl Database {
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
