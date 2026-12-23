//! Thin Tauri command layer for Tw2TG v0.5.0 channel reconciliation.
//!
//! Orchestrates request parameters and delegates all parsing, diffing,
//! backfill, and export logic to `xarchive-storage::reconcile`.

use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::State;
use xarchive_core::{
    ISSUE_RESOLUTION_IGNORED, ISSUE_RESOLUTION_OPEN, ISSUE_RESOLUTION_QUEUED_RETRY,
    ISSUE_RESOLUTION_RESOLVED, ReconcileOptions, ReconcileReport, ReconcileRetryCandidate,
    ReconcileScope,
};
use xarchive_storage::{
    DesktopResultJsonProvider, ReconcileIssueRecord, ReconcileRunRecord,
    build_reconcile_retry_candidates, export_reconcile_report_to_file, reconcile_channel,
};

use crate::RuntimeState;
use crate::clock::now_iso;
use crate::commands::open_batch_database;

const DEFAULT_RUN_LIST_LIMIT: usize = 20;
const MAX_RUN_LIST_LIMIT: usize = 200;

#[derive(Debug, Clone, Deserialize, ts_rs::TS)]
pub(crate) struct ReconcileDesktopJsonRequest {
    pub result_json_path: String,
    #[serde(default)]
    pub expected_chat_id: Option<String>,
    #[serde(default)]
    pub scope: Option<ReconcileScope>,
    #[serde(default)]
    pub include_local_disk_check: Option<bool>,
    #[serde(default)]
    pub dry_run: Option<bool>,
    #[serde(default)]
    pub allow_chat_id_mismatch: Option<bool>,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
pub(crate) struct ReconcileRunSummary {
    #[ts(type = "number")]
    pub id: i64,
    pub chat_id: String,
    pub provider_type: String,
    pub source_label: Option<String>,
    #[ts(type = "number")]
    pub missing_count: i64,
    #[ts(type = "number")]
    pub partial_count: i64,
    #[ts(type = "number")]
    pub duplicate_count: i64,
    #[ts(type = "number")]
    pub orphan_count: i64,
    #[ts(type = "number")]
    pub missing_local_count: i64,
    pub created_at: String,
}

impl ReconcileRunSummary {
    pub(crate) fn from_record(record: ReconcileRunRecord, missing_local_count: i64) -> Self {
        Self {
            id: record.id,
            chat_id: record.chat_id,
            provider_type: record.provider_type,
            source_label: record.source_label,
            missing_count: record.missing_count,
            partial_count: record.partial_count,
            duplicate_count: record.duplicate_count,
            orphan_count: record.orphan_count,
            missing_local_count,
            created_at: record.created_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
pub(crate) struct ReconcileIssueDto {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number")]
    pub run_id: i64,
    pub issue_type: String,
    pub tweet_id: Option<String>,
    pub chat_id: String,
    #[ts(type = "Record<string, unknown> | null")]
    pub payload: serde_json::Value,
    pub resolution: Option<String>,
}

impl From<ReconcileIssueRecord> for ReconcileIssueDto {
    fn from(record: ReconcileIssueRecord) -> Self {
        let payload = record
            .payload_json
            .as_deref()
            .and_then(|raw| serde_json::from_str::<serde_json::Value>(raw).ok())
            .unwrap_or(serde_json::Value::Null);
        Self {
            id: record.id,
            run_id: record.run_id,
            issue_type: record.issue_type,
            tweet_id: record.tweet_id,
            chat_id: record.chat_id,
            payload,
            resolution: record.resolution,
        }
    }
}

#[tauri::command]
pub(crate) fn reconcile_from_desktop_json(
    state: State<'_, Mutex<RuntimeState>>,
    request: ReconcileDesktopJsonRequest,
) -> Result<ReconcileReport, String> {
    let json_path = request.result_json_path.trim();
    if json_path.is_empty() {
        return Err("result_json_path must not be empty".to_owned());
    }

    let (database, archive_root, configured_chat_id) = {
        let state = state.lock().map_err(|e| e.to_string())?;
        let db = open_batch_database(&state)?;
        (
            db,
            state.download_root.clone(),
            state.config.telegram.chat_id.clone(),
        )
    };

    let expected_chat_id = request
        .expected_chat_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| configured_chat_id.trim().to_owned());

    if expected_chat_id.is_empty() {
        return Err("target Telegram chat_id is not configured".to_owned());
    }

    let scope = request.scope.unwrap_or_default();
    let provider = DesktopResultJsonProvider::from_path(
        PathBuf::from(json_path),
        Some(expected_chat_id.clone()),
        scope.clone(),
    );
    let options = ReconcileOptions {
        expected_chat_id,
        scope,
        include_local_disk_check: request.include_local_disk_check.unwrap_or(false),
        archive_root: Some(archive_root),
        dry_run: request.dry_run.unwrap_or(false),
        allow_chat_id_mismatch: request.allow_chat_id_mismatch.unwrap_or(false),
    };
    let now = now_iso();
    reconcile_channel(&database, &provider, &options, &now).map_err(|e| e.to_string())
}

#[tauri::command]
pub(crate) fn list_reconcile_runs(
    state: State<'_, Mutex<RuntimeState>>,
    limit: Option<usize>,
) -> Result<Vec<ReconcileRunSummary>, String> {
    let database = {
        let state = state.lock().map_err(|e| e.to_string())?;
        open_batch_database(&state)?
    };
    let bounded = limit
        .unwrap_or(DEFAULT_RUN_LIST_LIMIT)
        .clamp(1, MAX_RUN_LIST_LIMIT);
    let runs = database
        .list_reconcile_runs(bounded)
        .map_err(|e| e.to_string())?;
    let run_ids: Vec<i64> = runs.iter().map(|r| r.id).collect();
    let missing_local_counts = database
        .count_reconcile_missing_local_by_run(&run_ids)
        .unwrap_or_default();
    Ok(runs
        .into_iter()
        .map(|record| {
            let missing_local = missing_local_counts.get(&record.id).copied().unwrap_or(0);
            ReconcileRunSummary::from_record(record, missing_local)
        })
        .collect())
}

#[tauri::command]
pub(crate) fn list_reconcile_issues(
    state: State<'_, Mutex<RuntimeState>>,
    run_id: i64,
    issue_type: Option<String>,
    resolution: Option<String>,
) -> Result<Vec<ReconcileIssueDto>, String> {
    let database = {
        let state = state.lock().map_err(|e| e.to_string())?;
        open_batch_database(&state)?
    };
    let issue_type_filter = issue_type
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let resolution_filter = resolution
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let issues = database
        .list_reconcile_issues(run_id, issue_type_filter, resolution_filter)
        .map_err(|e| e.to_string())?;
    Ok(issues.into_iter().map(ReconcileIssueDto::from).collect())
}

#[tauri::command]
pub(crate) fn update_reconcile_issue_resolution(
    state: State<'_, Mutex<RuntimeState>>,
    issue_ids: Vec<i64>,
    resolution: String,
) -> Result<usize, String> {
    let normalized = resolution.trim().to_ascii_lowercase();
    if !matches!(
        normalized.as_str(),
        ISSUE_RESOLUTION_OPEN
            | ISSUE_RESOLUTION_QUEUED_RETRY
            | ISSUE_RESOLUTION_IGNORED
            | ISSUE_RESOLUTION_RESOLVED
    ) {
        return Err(format!(
            "invalid resolution `{resolution}` (expected `open`, `queued_retry`, `ignored`, or `resolved`)"
        ));
    }
    let database = {
        let state = state.lock().map_err(|e| e.to_string())?;
        open_batch_database(&state)?
    };
    database
        .update_reconcile_issue_resolution(&issue_ids, &normalized)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub(crate) fn export_reconcile_report(
    state: State<'_, Mutex<RuntimeState>>,
    run_id: i64,
    format: String,
    output_path: String,
) -> Result<String, String> {
    let trimmed_path = output_path.trim();
    if trimmed_path.is_empty() {
        return Err("output_path must not be empty".to_owned());
    }
    let database = {
        let state = state.lock().map_err(|e| e.to_string())?;
        open_batch_database(&state)?
    };
    let written =
        export_reconcile_report_to_file(&database, run_id, &format, &PathBuf::from(trimmed_path))
            .map_err(|e| e.to_string())?;
    Ok(written.display().to_string())
}

#[tauri::command]
pub(crate) fn get_reconcile_retry_plan(
    state: State<'_, Mutex<RuntimeState>>,
    run_id: i64,
    issue_ids: Option<Vec<i64>>,
) -> Result<Vec<ReconcileRetryCandidate>, String> {
    let database = {
        let state = state.lock().map_err(|e| e.to_string())?;
        open_batch_database(&state)?
    };
    build_reconcile_retry_candidates(&database, run_id, issue_ids.as_deref())
        .map_err(|e| e.to_string())
}
