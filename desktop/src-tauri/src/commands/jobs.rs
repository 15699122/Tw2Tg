//! Job read-model commands: recent jobs, paged jobs, history index, download
//! metrics and aggregate metrics.
//!
//! These read the persisted read-model directly and never take the executor
//! service handle, so they are deliberately separate from `commands::executor`.
//! Command names, argument shapes, serialized fields and error strings are the
//! registered IPC contract and must not change here.

use std::sync::Mutex;

use serde::Deserialize;
use tauri::State;
use xarchive_storage::Database;

use crate::RuntimeState;

#[derive(Debug, Clone, Deserialize, ts_rs::TS)]
pub(crate) struct ListJobsPageRequest {
    pub offset: u32,
    pub limit: u32,
    #[serde(default)]
    pub status_filter: Option<String>,
}

pub(crate) fn redact_job_errors(jobs: &mut [xarchive_storage::JobSummary], secrets: &[String]) {
    for job in jobs {
        job.last_error_message = job
            .last_error_message
            .as_deref()
            .map(|message| crate::logging::redact_line(message, secrets));
    }
}

#[tauri::command]
pub(crate) fn list_jobs(
    state: State<'_, Mutex<RuntimeState>>,
    limit: Option<u32>,
) -> Result<Vec<xarchive_storage::JobSummary>, String> {
    let state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    let mut jobs = match state.database.as_ref() {
        Some(database) => database
            .list_recent_jobs(limit.unwrap_or(20))
            .map_err(|error| error.to_string())?,
        None => Database::open(state.executor.database_path())
            .map_err(|error| error.to_string())?
            .list_recent_jobs(limit.unwrap_or(20))
            .map_err(|error| error.to_string())?,
    };
    redact_job_errors(&mut jobs, &state.config.log_secrets());
    Ok(jobs)
}

#[tauri::command]
pub(crate) fn list_jobs_page(
    state: State<'_, Mutex<RuntimeState>>,
    request: ListJobsPageRequest,
) -> Result<xarchive_storage::PagedJobs, String> {
    let state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    let mut page = match state.database.as_ref() {
        Some(database) => database.list_jobs_page_filtered(
            request.offset,
            request.limit,
            request.status_filter.as_deref(),
        ),
        None => Database::open(state.executor.database_path()).and_then(|db| {
            db.list_jobs_page_filtered(
                request.offset,
                request.limit,
                request.status_filter.as_deref(),
            )
        }),
    }
    .map_err(|error| error.to_string())?;
    redact_job_errors(&mut page.jobs, &state.config.log_secrets());
    Ok(page)
}

#[tauri::command]
pub(crate) fn get_job_history_index(
    state: State<'_, Mutex<RuntimeState>>,
    job_id: String,
) -> Result<Option<u32>, String> {
    if job_id.trim().is_empty() || job_id.len() > 200 {
        return Err("invalid job id".to_owned());
    }
    let state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    match state.database.as_ref() {
        Some(database) => database.job_history_index(&job_id),
        None => Database::open(state.executor.database_path())
            .and_then(|db| db.job_history_index(&job_id)),
    }
    .map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) fn get_job_download_metrics(
    state: State<'_, Mutex<RuntimeState>>,
    job_id: String,
) -> Result<Option<xarchive_storage::JobDownloadMetrics>, String> {
    if job_id.trim().is_empty() || job_id.len() > 200 {
        return Err("invalid job id".to_owned());
    }
    let state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    match state.database.as_ref() {
        Some(database) => database.job_download_metrics(&job_id),
        None => Database::open(state.executor.database_path())
            .and_then(|db| db.job_download_metrics(&job_id)),
    }
    .map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) fn get_job_metrics(
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<xarchive_storage::JobMetrics, String> {
    let state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    match state.database.as_ref() {
        Some(database) => database.job_metrics().map_err(|error| error.to_string()),
        None => Database::open(state.executor.database_path())
            .map_err(|error| error.to_string())?
            .job_metrics()
            .map_err(|error| error.to_string()),
    }
}

#[tauri::command]
pub(crate) fn clear_terminal_jobs(state: State<'_, Mutex<RuntimeState>>) -> Result<u64, String> {
    let mut state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    match state.database.as_mut() {
        Some(database) => database
            .clear_terminal_jobs()
            .map_err(|error| error.to_string()),
        None => Database::open(state.executor.database_path())
            .map_err(|error| error.to_string())?
            .clear_terminal_jobs()
            .map_err(|error| error.to_string()),
    }
}

#[tauri::command]
pub(crate) fn delete_terminal_job(
    state: State<'_, Mutex<RuntimeState>>,
    job_id: String,
) -> Result<bool, String> {
    if job_id.trim().is_empty() || job_id.len() > 200 {
        return Err("invalid job id".to_owned());
    }
    let mut state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    match state.database.as_mut() {
        Some(database) => database
            .delete_terminal_job(&job_id)
            .map_err(|error| error.to_string()),
        None => Database::open(state.executor.database_path())
            .map_err(|error| error.to_string())?
            .delete_terminal_job(&job_id)
            .map_err(|error| error.to_string()),
    }
}

pub(crate) fn validate_tweet_external_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.len() > 512
        || trimmed
            .chars()
            .any(|ch| ch.is_whitespace() || ch.is_control())
    {
        return Err("无效的推文链接".to_owned());
    }
    let allowed = trimmed.starts_with("https://x.com/")
        || trimmed.starts_with("https://twitter.com/")
        || trimmed.starts_with("https://mobile.twitter.com/");
    if !allowed {
        return Err("仅允许打开 X / Twitter 推文链接".to_owned());
    }
    Ok(trimmed.to_owned())
}

#[tauri::command]
pub(crate) fn open_tweet_url(url: String) -> Result<(), String> {
    let validated = validate_tweet_external_url(&url)?;
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut cmd = std::process::Command::new("explorer");
        cmd.arg(&validated);
        crate::platform::hide_console_window(&mut cmd);
        cmd
    };
    #[cfg(target_os = "macos")]
    let mut command = {
        let mut cmd = std::process::Command::new("open");
        cmd.arg(&validated);
        cmd
    };
    #[cfg(target_os = "linux")]
    let mut command = {
        let mut cmd = std::process::Command::new("xdg-open");
        cmd.arg(&validated);
        cmd
    };
    command
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("无法在浏览器打开推文链接：{error}"))
}

#[tauri::command]
pub(crate) fn mark_orphan_job_interrupted(
    state: State<'_, Mutex<RuntimeState>>,
    job_id: String,
) -> Result<bool, String> {
    if job_id.trim().is_empty() || job_id.len() > 200 {
        return Err("invalid job id".to_owned());
    }
    let now = crate::runtime::timestamp_marker();
    let mut state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    match state.database.as_mut() {
        Some(database) => database
            .mark_orphan_job_interrupted(&job_id, &now)
            .map_err(|error| error.to_string()),
        None => Database::open(state.executor.database_path())
            .map_err(|error| error.to_string())?
            .mark_orphan_job_interrupted(&job_id, &now)
            .map_err(|error| error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::validate_tweet_external_url;

    #[test]
    fn validates_only_x_and_twitter_https_urls() {
        assert_eq!(
            validate_tweet_external_url("https://x.com/i/status/2134139161045340672").unwrap(),
            "https://x.com/i/status/2134139161045340672"
        );
        assert!(validate_tweet_external_url("https://twitter.com/user/status/123").is_ok());
        assert!(validate_tweet_external_url("https://mobile.twitter.com/user/status/123").is_ok());
        assert!(validate_tweet_external_url("").is_err());
        assert!(validate_tweet_external_url("http://x.com/i/status/123").is_err());
        assert!(validate_tweet_external_url("file:///etc/passwd").is_err());
        assert!(validate_tweet_external_url("javascript:alert(1)").is_err());
        assert!(validate_tweet_external_url("https://evil.example/status/123").is_err());
        assert!(validate_tweet_external_url("https://x.com.evil.example/status/123").is_err());
        assert!(validate_tweet_external_url("https://x.com/i/status/123 && calc").is_err());
        assert!(validate_tweet_external_url("https://x.com/i/status/123\ncalc").is_err());
    }
}
