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

    /// Permanently delete a single terminal job record (`COMPLETE`, `FAILED`,
    /// `CANCELLED`, `INTERRUPTED`, `AUTH_REQUIRED`) while refusing to delete
    /// any active/in-flight job.
    pub fn delete_terminal_job(&mut self, job_id: &str) -> Result<bool, StorageError> {
        let tx = self.connection.transaction()?;
        let is_terminal: Option<String> = tx
            .query_row(
                "SELECT state FROM jobs WHERE id = ?1",
                params![job_id],
                |row| row.get(0),
            )
            .ok();
        let Some(state) = is_terminal else {
            return Ok(false);
        };
        if !matches!(
            state.as_str(),
            "COMPLETE" | "FAILED" | "CANCELLED" | "INTERRUPTED" | "AUTH_REQUIRED"
        ) {
            return Ok(false);
        }
        tx.execute(
            "UPDATE batch_candidates SET job_id = NULL WHERE job_id = ?1",
            params![job_id],
        )?;
        tx.execute("DELETE FROM events WHERE job_id = ?1", params![job_id])?;
        let deleted = tx.execute("DELETE FROM jobs WHERE id = ?1", params![job_id])?;
        tx.commit()?;
        Ok(deleted > 0)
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
mod tests {
    use crate::Database;

    #[test]
    fn delete_terminal_job_removes_only_target_and_refuses_active() {
        let mut db = Database::open_in_memory().expect("in-memory db");
        let now = "2026-12-22T08:00:00Z";
        let jobs = [
            ("job-failed", "111", "FAILED"),
            ("job-complete", "112", "COMPLETE"),
            ("job-cancelled", "113", "CANCELLED"),
            ("job-interrupted", "114", "INTERRUPTED"),
            ("job-auth", "115", "AUTH_REQUIRED"),
            ("job-queued", "116", "QUEUED"),
            ("job-active", "117", "DOWNLOADING"),
        ];
        for (job_id, tweet_id, state) in jobs {
            db.connection
                .execute(
                    "INSERT INTO tweets (tweet_id, canonical_url, tweet_type, created_at, updated_at)
                     VALUES (?1, ?2, 'original', ?3, ?3)",
                    rusqlite::params![tweet_id, format!("https://x.com/i/status/{tweet_id}"), now],
                )
                .unwrap();
            let tweet_row_id = db.connection.last_insert_rowid();
            db.connection
                .execute(
                    "INSERT INTO jobs (id, tweet_id, job_type, state, created_at, updated_at)
                     VALUES (?1, ?2, 'archive', ?3, ?4, ?4)",
                    rusqlite::params![job_id, tweet_row_id, state, now],
                )
                .unwrap();
        }
        db.connection
            .execute(
                "INSERT INTO events (job_id, event_type, previous_state, new_state, created_at)
                 VALUES ('job-failed', 'JOB_STATE_CHANGED', 'DOWNLOADING', 'FAILED', ?1)",
                [now],
            )
            .unwrap();

        assert!(db.delete_terminal_job("job-failed").unwrap());
        assert!(!db.delete_terminal_job("job-failed").unwrap());
        assert!(db.delete_terminal_job("job-cancelled").unwrap());
        assert!(db.delete_terminal_job("job-interrupted").unwrap());
        assert!(db.delete_terminal_job("job-auth").unwrap());
        assert!(!db.delete_terminal_job("job-queued").unwrap());
        assert!(!db.delete_terminal_job("job-active").unwrap());
        assert!(!db.delete_terminal_job("job-missing").unwrap());

        let event_count: i64 = db
            .connection
            .query_row(
                "SELECT COUNT(*) FROM events WHERE job_id = 'job-failed'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(event_count, 0);

        let remaining: Vec<String> = db
            .connection
            .prepare("SELECT id FROM jobs ORDER BY id ASC")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(remaining, vec!["job-active", "job-complete", "job-queued"]);
    }

    #[test]
    fn complete_terminal_for_attempt_deletes_prior_failed_jobs_for_same_tweet() {
        let mut db = Database::open_in_memory().unwrap();
        let now = "2026-12-27T14:32:45Z";
        db.connection
            .execute(
                "INSERT INTO tweets (tweet_id, canonical_url, tweet_type, created_at, updated_at)
                 VALUES (?1, ?2, 'post', ?3, ?3)",
                rusqlite::params![
                    "2128819380398203350",
                    "https://x.com/i/status/2128819380398203350",
                    now
                ],
            )
            .unwrap();
        let tweet_a = db.connection.last_insert_rowid();
        db.connection
            .execute(
                "INSERT INTO tweets (tweet_id, canonical_url, tweet_type, created_at, updated_at)
                 VALUES (?1, ?2, 'post', ?3, ?3)",
                rusqlite::params![
                    "2128819380398203351",
                    "https://x.com/i/status/2128819380398203351",
                    now
                ],
            )
            .unwrap();
        let tweet_b = db.connection.last_insert_rowid();

        db.create_archive_job("job-a-failed", tweet_a, "2026-12-27T14:32:45Z")
            .unwrap();
        db.connection
            .execute(
                "UPDATE jobs SET state = 'FAILED' WHERE id = 'job-a-failed'",
                [],
            )
            .unwrap();

        db.create_archive_job("job-a-interrupted", tweet_a, "2026-12-27T14:33:00Z")
            .unwrap();
        db.connection
            .execute(
                "UPDATE jobs SET state = 'INTERRUPTED' WHERE id = 'job-a-interrupted'",
                [],
            )
            .unwrap();

        db.create_archive_job("job-b-failed", tweet_b, "2026-12-27T14:33:10Z")
            .unwrap();
        db.connection
            .execute(
                "UPDATE jobs SET state = 'FAILED' WHERE id = 'job-b-failed'",
                [],
            )
            .unwrap();

        db.create_archive_job("job-a-retry", tweet_a, "2026-12-27T14:36:01Z")
            .unwrap();
        db.connection
            .execute(
                "UPDATE jobs SET state = 'DOWNLOADED', attempt_count = 1 WHERE id = 'job-a-retry'",
                [],
            )
            .unwrap();

        let completed = db
            .complete_terminal_for_attempt(
                "job-a-retry",
                1,
                "Tweets/2128819380398203350",
                1,
                "2026-12-27T14:36:08Z",
            )
            .unwrap();
        assert!(completed);
        assert!(db.job_summary("job-a-retry").unwrap().is_some());
        assert!(db.job_summary("job-a-failed").unwrap().is_none());
        assert!(db.job_summary("job-a-interrupted").unwrap().is_none());
        assert!(db.job_summary("job-b-failed").unwrap().is_some());
    }

    #[test]
    fn complete_terminal_for_attempt_preserves_newer_and_concurrent_same_tweet_jobs() {
        let mut db = Database::open_in_memory().unwrap();
        let now = "2026-12-27T14:32:45Z";
        db.connection
            .execute(
                "INSERT INTO tweets (tweet_id, canonical_url, tweet_type, created_at, updated_at)
                 VALUES (?1, ?2, 'post', ?3, ?3)",
                rusqlite::params![
                    "2128819380398203399",
                    "https://x.com/i/status/2128819380398203399",
                    now
                ],
            )
            .unwrap();
        let tweet_a = db.connection.last_insert_rowid();

        // Older failed job (should be deleted)
        db.create_archive_job("job-older-failed", tweet_a, "2026-12-27T14:32:00Z")
            .unwrap();
        db.connection
            .execute(
                "UPDATE jobs SET state = 'FAILED' WHERE id = 'job-older-failed'",
                [],
            )
            .unwrap();

        // Same-timestamp earlier failed job (rowid < completing job -> should be deleted)
        db.create_archive_job("job-same-ts-earlier", tweet_a, "2026-12-27T14:36:01Z")
            .unwrap();
        db.connection
            .execute(
                "UPDATE jobs SET state = 'FAILED' WHERE id = 'job-same-ts-earlier'",
                [],
            )
            .unwrap();

        // The completing job
        db.create_archive_job("job-current", tweet_a, "2026-12-27T14:36:01Z")
            .unwrap();
        db.connection
            .execute(
                "UPDATE jobs SET state = 'DOWNLOADED', attempt_count = 1 WHERE id = 'job-current'",
                [],
            )
            .unwrap();

        // Same-timestamp later failed job (rowid > completing job -> MUST be preserved)
        db.connection
            .execute(
                "INSERT INTO jobs (id, tweet_id, job_type, state, created_at, updated_at)
                 VALUES ('job-same-ts-later', ?1, 'archive', 'FAILED', '2026-12-27T14:36:01Z', '2026-12-27T14:36:01Z')",
                rusqlite::params![tweet_a],
            )
            .unwrap();

        // Strictly later failed job (created_at > completing job -> MUST be preserved)
        db.connection
            .execute(
                "INSERT INTO jobs (id, tweet_id, job_type, state, created_at, updated_at)
                 VALUES ('job-newer-failed', ?1, 'archive', 'FAILED', '2026-12-27T14:36:05Z', '2026-12-27T14:36:05Z')",
                rusqlite::params![tweet_a],
            )
            .unwrap();

        // Later cancelled retry job (created_at > completing job -> MUST be preserved)
        db.connection
            .execute(
                "INSERT INTO jobs (id, tweet_id, job_type, state, created_at, updated_at)
                 VALUES ('job-newer-cancelled', ?1, 'archive', 'CANCELLED', '2026-12-27T14:36:06Z', '2026-12-27T14:36:06Z')",
                rusqlite::params![tweet_a],
            )
            .unwrap();

        let completed = db
            .complete_terminal_for_attempt(
                "job-current",
                1,
                "Tweets/2128819380398203399",
                1,
                "2026-12-27T14:36:08Z",
            )
            .unwrap();
        assert!(completed);
        assert!(db.job_summary("job-current").unwrap().is_some());
        assert!(db.job_summary("job-older-failed").unwrap().is_none());
        assert!(db.job_summary("job-same-ts-earlier").unwrap().is_none());
        assert!(db.job_summary("job-same-ts-later").unwrap().is_some());
        assert!(db.job_summary("job-newer-failed").unwrap().is_some());
        assert!(db.job_summary("job-newer-cancelled").unwrap().is_some());
    }
}
