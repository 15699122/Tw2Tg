use std::collections::BTreeMap;

use rusqlite::{OptionalExtension, params, params_from_iter};
use xarchive_core::{JobEvent, JobState};

use super::{JOB_SUMMARY_COLUMNS, job_summary_from_row};
use crate::{
    Database, JobDownloadMetrics, JobEventRecord, JobMetrics, JobSummary, PagedJobs, StorageError,
};

impl Database {
    pub fn job_metrics(&self) -> Result<JobMetrics, StorageError> {
        let (total, active, downloading, pushing, completed, failed): (
            i64,
            i64,
            i64,
            i64,
            i64,
            i64,
        ) = self.connection.query_row(
            "SELECT COUNT(*),\
                COALESCE(SUM(CASE WHEN jobs.state IN ('QUEUED','VALIDATING','METADATA_READY','TG_METADATA_SENDING','TG_METADATA_SENT','DOWNLOADING','DOWNLOADED','TG_MEDIA_UPLOADING') OR EXISTS (SELECT 1 FROM telegram_outbox o WHERE o.tweet_id = jobs.tweet_id AND o.state IN ('QUEUED','IN_FLIGHT','RETRY_WAIT')) THEN 1 ELSE 0 END), 0),\
                COALESCE(SUM(CASE WHEN jobs.state IN ('QUEUED','VALIDATING','METADATA_READY','DOWNLOADING','DOWNLOADED') THEN 1 ELSE 0 END), 0),\
                COALESCE(SUM(CASE WHEN jobs.state IN ('TG_METADATA_SENDING','TG_METADATA_SENT','TG_MEDIA_UPLOADING') OR EXISTS (SELECT 1 FROM telegram_outbox o WHERE o.tweet_id = jobs.tweet_id AND o.state IN ('QUEUED','IN_FLIGHT','RETRY_WAIT')) THEN 1 ELSE 0 END), 0),\
                COALESCE(SUM(CASE WHEN jobs.state = 'COMPLETE' THEN 1 ELSE 0 END), 0),\
                COALESCE(SUM(CASE WHEN jobs.state = 'FAILED' THEN 1 ELSE 0 END), 0)\
             FROM jobs",
            [],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ))
            },
        )?;
        Ok(JobMetrics {
            total: total.max(0) as u64,
            active: active.max(0) as u64,
            downloading: downloading.max(0) as u64,
            pushing: pushing.max(0) as u64,
            completed: completed.max(0) as u64,
            failed: failed.max(0) as u64,
        })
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

    pub fn archive_attempt(&self, job_id: &str) -> Result<u32, StorageError> {
        let value: i64 = self.connection.query_row(
            "SELECT attempt_count FROM jobs WHERE id = ?1",
            params![job_id],
            |row| row.get(0),
        )?;
        Ok(value.clamp(0, i64::from(u32::MAX)) as u32)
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
        self.list_jobs_page_filtered(offset, limit, None)
    }

    pub fn list_jobs_page_filtered(
        &self,
        offset: u32,
        limit: u32,
        status_filter: Option<&str>,
    ) -> Result<PagedJobs, StorageError> {
        let limit = i64::from(limit.clamp(1, 100));
        let offset = i64::from(offset);
        let where_clause = match status_filter.map(str::trim).filter(|v| !v.is_empty()) {
            None | Some("all") => "",
            Some("active") => {
                " WHERE (jobs.state IN ('QUEUED','VALIDATING','METADATA_READY','TG_METADATA_SENDING','TG_METADATA_SENT','DOWNLOADING','DOWNLOADED','TG_MEDIA_UPLOADING') OR EXISTS (SELECT 1 FROM telegram_outbox o WHERE o.tweet_id = jobs.tweet_id AND o.state IN ('QUEUED','IN_FLIGHT','RETRY_WAIT')))"
            }
            Some("downloading") => {
                " WHERE jobs.state IN ('QUEUED','VALIDATING','METADATA_READY','DOWNLOADING','DOWNLOADED')"
            }
            Some("pushing") => {
                " WHERE (jobs.state IN ('TG_METADATA_SENDING','TG_METADATA_SENT','TG_MEDIA_UPLOADING') OR EXISTS (SELECT 1 FROM telegram_outbox o WHERE o.tweet_id = jobs.tweet_id AND o.state IN ('QUEUED','IN_FLIGHT','RETRY_WAIT')))"
            }
            Some("completed") => " WHERE jobs.state = 'COMPLETE'",
            Some("failed") => " WHERE jobs.state = 'FAILED'",
            Some("stopped") => " WHERE jobs.state IN ('CANCELLED','INTERRUPTED')",
            Some(other) => return Err(StorageError::InvalidState(other.to_owned())),
        };
        let count_sql = format!("SELECT COUNT(*) FROM jobs{where_clause}");
        let total: i64 = self
            .connection
            .query_row(&count_sql, [], |row| row.get(0))?;
        let mut statement = self.connection.prepare(&format!(
            "SELECT {JOB_SUMMARY_COLUMNS} FROM jobs JOIN tweets ON tweets.id = jobs.tweet_id{where_clause} ORDER BY jobs.created_at DESC, jobs.id DESC LIMIT ?1 OFFSET ?2"
        ))?;
        let rows = statement.query_map(params![limit, offset], job_summary_from_row)?;
        let jobs = rows.collect::<Result<Vec<_>, _>>()?;
        let job_ids: Vec<String> = jobs.iter().map(|job| job.job_id.clone()).collect();
        let download_metrics = self.job_download_metrics_for_ids(&job_ids)?;
        Ok(PagedJobs {
            jobs,
            total: total.max(0) as u64,
            offset: offset.clamp(0, u32::MAX as i64) as u32,
            limit: limit as u32,
            download_metrics,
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

    pub fn job_download_metrics_for_ids(
        &self,
        job_ids: &[String],
    ) -> Result<BTreeMap<String, JobDownloadMetrics>, StorageError> {
        if job_ids.is_empty() {
            return Ok(BTreeMap::new());
        }
        let placeholders = std::iter::repeat_n("?", job_ids.len())
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "SELECT job_id, backend, download_started_at, download_finished_at, task_finished_at, downloaded_bytes, download_duration_ms, attempt_count FROM download_task_metrics WHERE job_id IN ({placeholders})"
        );
        let mut statement = self.connection.prepare(&sql)?;
        let rows = statement.query_map(params_from_iter(job_ids.iter()), |row| {
            Ok(JobDownloadMetrics {
                job_id: row.get(0)?,
                backend: row.get(1)?,
                download_started_at: row.get(2)?,
                download_finished_at: row.get(3)?,
                task_finished_at: row.get(4)?,
                downloaded_bytes: row.get::<_, Option<i64>>(5)?.map(|n| n.max(0) as u64),
                download_duration_ms: row.get::<_, Option<i64>>(6)?.map(|n| n.max(0) as u64),
                attempt_count: row.get::<_, i64>(7)?.clamp(0, u32::MAX as i64) as u32,
            })
        })?;
        let mut map = BTreeMap::new();
        for row in rows {
            let item = row?;
            map.insert(item.job_id.clone(), item);
        }
        Ok(map)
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
}
