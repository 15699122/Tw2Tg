//! Reconciliation report export (JSON / Excel-friendly UTF-8 BOM CSV) and
//! retry-candidate extraction for Batch 3 retry queue integration.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use xarchive_core::{
    ISSUE_TYPE_MISSING, ISSUE_TYPE_PARTIAL_ALBUM, ReconcileError, ReconcileRetryCandidate,
};

use crate::Database;

/// Render a persisted reconciliation run and its issues as formatted JSON or
/// RFC 4180 CSV (with UTF-8 BOM for Windows Excel compatibility).
pub fn export_reconcile_report_to_string(
    db: &Database,
    run_id: i64,
    format: &str,
) -> Result<String, ReconcileError> {
    let run = db
        .get_reconcile_run(run_id)
        .map_err(|e| ReconcileError::Storage(e.to_string()))?
        .ok_or_else(|| ReconcileError::InvalidInput(format!("reconcile run {run_id} not found")))?;
    let issues = db
        .list_reconcile_issues(run_id, None, None)
        .map_err(|e| ReconcileError::Storage(e.to_string()))?;

    match format.trim().to_ascii_lowercase().as_str() {
        "json" => {
            let issue_values: Vec<Value> = issues
                .into_iter()
                .map(|issue| {
                    let payload = issue
                        .payload_json
                        .as_deref()
                        .and_then(|raw| serde_json::from_str::<Value>(raw).ok())
                        .unwrap_or(Value::Null);
                    json!({
                        "id": issue.id,
                        "run_id": issue.run_id,
                        "issue_type": issue.issue_type,
                        "tweet_id": issue.tweet_id,
                        "chat_id": issue.chat_id,
                        "payload": payload,
                        "resolution": issue.resolution,
                    })
                })
                .collect();
            let doc = json!({
                "run": run,
                "issues": issue_values,
            });
            serde_json::to_string_pretty(&doc)
                .map_err(|e| ReconcileError::Storage(format!("JSON export failed: {e}")))
        }
        "csv" => {
            // Prefix with UTF-8 BOM so Windows Excel detects UTF-8 automatically.
            let mut out = String::from("\u{FEFF}");
            out.push_str(
                "issue_id,run_id,chat_id,provider_type,source_label,created_at,issue_type,tweet_id,resolution,payload_json\r\n",
            );
            let source_label = run.source_label.as_deref().unwrap_or("");
            for issue in issues {
                let row = [
                    issue.id.to_string(),
                    issue.run_id.to_string(),
                    issue.chat_id,
                    run.provider_type.clone(),
                    source_label.to_owned(),
                    run.created_at.clone(),
                    issue.issue_type,
                    issue.tweet_id.unwrap_or_default(),
                    issue.resolution.unwrap_or_default(),
                    issue.payload_json.unwrap_or_default(),
                ];
                let escaped: Vec<String> = row.iter().map(|cell| csv_escape(cell)).collect();
                out.push_str(&escaped.join(","));
                out.push_str("\r\n");
            }
            Ok(out)
        }
        other => Err(ReconcileError::InvalidInput(format!(
            "unsupported export format `{other}` (expected `json` or `csv`)"
        ))),
    }
}

/// Write a persisted reconciliation report to `output_path` atomically.
pub fn export_reconcile_report_to_file(
    db: &Database,
    run_id: i64,
    format: &str,
    output_path: &Path,
) -> Result<PathBuf, ReconcileError> {
    let content = export_reconcile_report_to_string(db, run_id, format)?;
    if let Some(parent) = output_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| {
            ReconcileError::Io(format!(
                "failed to create export directory `{}`: {e}",
                parent.display()
            ))
        })?;
    }
    fs::write(output_path, content.as_bytes()).map_err(|e| {
        ReconcileError::Io(format!(
            "failed to write reconcile report `{}`: {e}",
            output_path.display()
        ))
    })?;
    Ok(output_path.to_path_buf())
}

/// Extract retryable `(tweet_id, missing_media_asset_ids)` candidates from
/// `missing` and `partial_album` issues belonging to `run_id`.
///
/// If `issue_ids` is `Some`, only those selected issue IDs are included.
/// Issues already marked `"ignored"` or `"resolved"` are skipped unless
/// explicitly requested by ID.
pub fn build_reconcile_retry_candidates(
    db: &Database,
    run_id: i64,
    issue_ids: Option<&[i64]>,
) -> Result<Vec<ReconcileRetryCandidate>, ReconcileError> {
    let issues = db
        .list_reconcile_issues(run_id, None, None)
        .map_err(|e| ReconcileError::Storage(e.to_string()))?;

    let filter_set: Option<HashSet<i64>> = issue_ids.map(|ids| ids.iter().copied().collect());
    let mut candidates = Vec::new();

    for issue in issues {
        if !matches!(
            issue.issue_type.as_str(),
            ISSUE_TYPE_MISSING | ISSUE_TYPE_PARTIAL_ALBUM
        ) {
            continue;
        }
        if let Some(ref wanted) = filter_set {
            if !wanted.contains(&issue.id) {
                continue;
            }
        } else if matches!(issue.resolution.as_deref(), Some("ignored" | "resolved")) {
            continue;
        }

        let Some(tweet_id) = issue.tweet_id else {
            continue;
        };

        let missing_media_asset_ids = issue
            .payload_json
            .as_deref()
            .and_then(|raw| serde_json::from_str::<Value>(raw).ok())
            .and_then(|val| val.get("missing_media_asset_ids").cloned())
            .and_then(|arr| arr.as_array().cloned())
            .map(|items| items.into_iter().filter_map(|v| v.as_i64()).collect())
            .unwrap_or_default();

        candidates.push(ReconcileRetryCandidate {
            issue_id: issue.id,
            issue_type: issue.issue_type,
            tweet_id,
            chat_id: issue.chat_id,
            missing_media_asset_ids,
        });
    }

    Ok(candidates)
}

fn csv_escape(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        let doubled = field.replace('"', "\"\"");
        format!("\"{doubled}\"")
    } else {
        field.to_owned()
    }
}
