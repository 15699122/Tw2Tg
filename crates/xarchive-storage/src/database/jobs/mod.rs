//! Job persistence, attempt lifecycle, queries, and terminal cleanup.

use std::io;
use xarchive_core::JobState;

use crate::JobSummary;

mod cleanup;
mod lifecycle;
mod queries;
#[cfg(test)]
mod tests;

pub(super) const JOB_SUMMARY_COLUMNS: &str = "jobs.id, tweets.tweet_id, tweets.tweet_type, jobs.state, jobs.created_at, jobs.updated_at, jobs.last_error_code, jobs.last_error_message";

pub(super) fn job_summary_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<JobSummary> {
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
