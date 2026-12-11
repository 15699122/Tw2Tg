use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::State;
use xarchive_storage::{
    ArchiveCompleteness, ArchiveCompletenessOptions, ArchivedLibraryCard, ArchivedLibraryFilter,
    CompletenessIssue, FileStore, KnownBatchAccount, evaluate_archive_completeness,
};

use crate::RuntimeState;

use super::open_batch_database;

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct LibraryQueryRequest {
    pub query: Option<String>,
    pub username: Option<String>,
    pub media_kind: Option<String>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct LibraryItemView {
    #[serde(flatten)]
    pub card: ArchivedLibraryCard,
    pub preview_path: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct LibraryPageView {
    pub items: Vec<LibraryItemView>,
    pub total: u64,
    pub limit: u32,
    pub offset: u32,
}

fn resolve_archive_subdir(archive_root: &Path, relative_dir: &str) -> Result<PathBuf, String> {
    let trimmed = relative_dir.trim();
    if trimmed.is_empty() {
        return Err("archive directory is empty".to_owned());
    }
    let rel = Path::new(trimmed);
    if rel.is_absolute()
        || rel.components().any(|component| {
            matches!(
                component,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        return Err("archive directory escapes archive root".to_owned());
    }
    Ok(archive_root.join(rel))
}

#[tauri::command]
pub(crate) fn list_archived_library(
    request: Option<LibraryQueryRequest>,
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<LibraryPageView, String> {
    let req = request.unwrap_or_default();
    let (archive_root, database) = {
        let guard = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        let root = guard.download_root.clone();
        let db = open_batch_database(&guard)?;
        (root, db)
    };

    let page = database
        .query_archived_library(&ArchivedLibraryFilter {
            query: req.query,
            username: req.username,
            media_kind: req.media_kind,
            limit: req.limit.unwrap_or(24),
            offset: req.offset.unwrap_or(0),
        })
        .map_err(|error| error.to_string())?;

    let items = page
        .items
        .into_iter()
        .map(|card| {
            let preview_path = card.preview_relative_path.as_deref().and_then(|rel| {
                let dir = resolve_archive_subdir(&archive_root, &card.archive_directory).ok()?;
                let full = resolve_archive_subdir(&dir, rel).ok()?;
                full.is_file().then(|| full.to_string_lossy().into_owned())
            });
            LibraryItemView { card, preview_path }
        })
        .collect();

    Ok(LibraryPageView {
        items,
        total: page.total,
        limit: page.limit,
        offset: page.offset,
    })
}

#[tauri::command]
pub(crate) fn open_archived_tweet_folder(
    archive_directory: String,
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<(), String> {
    let archive_root = {
        let guard = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        guard.download_root.clone()
    };
    let target = resolve_archive_subdir(&archive_root, &archive_directory)?;
    if !target.exists() {
        return Err(format!(
            "archive folder does not exist: {}",
            target.display()
        ));
    }
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut cmd = std::process::Command::new("explorer");
        cmd.arg(&target);
        cmd
    };
    #[cfg(target_os = "linux")]
    let mut command = {
        let mut cmd = std::process::Command::new("xdg-open");
        cmd.arg(&target);
        cmd
    };
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    let mut command = {
        let mut cmd = std::process::Command::new("open");
        cmd.arg(&target);
        cmd
    };
    command
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("failed to open archive folder: {error}"))
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct IncompleteArchiveItem {
    pub tweet_id: String,
    pub username: Option<String>,
    pub archive_directory: String,
    pub issues: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct ArchiveAuditReport {
    pub scanned: u64,
    pub complete: u64,
    pub deep: bool,
    pub incomplete: Vec<IncompleteArchiveItem>,
}

fn format_completeness_issue(issue: &CompletenessIssue) -> String {
    match issue {
        CompletenessIssue::MissingDirectory { archive_directory } => {
            format!("归档目录缺失：{archive_directory}")
        }
        CompletenessIssue::MediaPathInvalid { media_index } => {
            format!("媒体路径非法（#{media_index}）")
        }
        CompletenessIssue::MissingMedia { relative_path } => {
            format!("媒体文件缺失：{relative_path}")
        }
        CompletenessIssue::SizeMismatch {
            relative_path,
            expected,
            actual,
        } => format!("文件大小不一致：{relative_path}（预期 {expected}B，实际 {actual}B）"),
        CompletenessIssue::DigestMismatch { relative_path } => {
            format!("SHA-256 校验不一致：{relative_path}")
        }
        CompletenessIssue::MediaNotRecorded { expected, recorded } => {
            format!("媒体记录不完整（预期 {expected}，已记录 {recorded}）")
        }
    }
}

#[tauri::command]
pub(crate) fn list_known_batch_accounts(
    limit: Option<u32>,
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<Vec<KnownBatchAccount>, String> {
    let database = {
        let guard = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        open_batch_database(&guard)?
    };
    database
        .list_known_batch_accounts(limit.unwrap_or(50))
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) fn audit_archive_completeness(
    deep: Option<bool>,
    limit: Option<u32>,
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<ArchiveAuditReport, String> {
    let deep_mode = deep.unwrap_or(false);
    let (archive_root, database) = {
        let guard = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        (guard.download_root.clone(), open_batch_database(&guard)?)
    };
    let page = database
        .query_archived_library(&ArchivedLibraryFilter {
            limit: limit.unwrap_or(100).clamp(1, 100),
            offset: 0,
            ..Default::default()
        })
        .map_err(|error| error.to_string())?;

    let files = FileStore::new(archive_root).map_err(|error| error.to_string())?;
    let options = if deep_mode {
        ArchiveCompletenessOptions::with_digest_verification()
    } else {
        ArchiveCompletenessOptions::fast()
    };

    let mut scanned = 0_u64;
    let mut complete = 0_u64;
    let mut incomplete = Vec::new();
    for card in page.items {
        scanned += 1;
        match database.tweet_archive_facts(&card.tweet_id) {
            Ok(Some(facts)) => {
                match evaluate_archive_completeness(&files, &facts, None, &options) {
                    ArchiveCompleteness::Complete => {
                        complete += 1;
                    }
                    ArchiveCompleteness::Incomplete(issues) => {
                        incomplete.push(IncompleteArchiveItem {
                            tweet_id: card.tweet_id,
                            username: card.username,
                            archive_directory: card.archive_directory,
                            issues: issues.iter().map(format_completeness_issue).collect(),
                        });
                    }
                }
            }
            Ok(None) => {
                incomplete.push(IncompleteArchiveItem {
                    tweet_id: card.tweet_id,
                    username: card.username,
                    archive_directory: card.archive_directory,
                    issues: vec!["缺少归档事实记录".to_owned()],
                });
            }
            Err(error) => {
                incomplete.push(IncompleteArchiveItem {
                    tweet_id: card.tweet_id,
                    username: card.username,
                    archive_directory: card.archive_directory,
                    issues: vec![format!("读取归档事实失败：{error}")],
                });
            }
        }
    }

    Ok(ArchiveAuditReport {
        scanned,
        complete,
        deep: deep_mode,
        incomplete,
    })
}

#[cfg(test)]
mod tests {
    use super::resolve_archive_subdir;
    use std::path::Path;

    #[test]
    fn rejects_parent_traversal_and_absolute_paths() {
        let root = Path::new("archive_root");
        assert!(resolve_archive_subdir(root, "../secret").is_err());
        assert!(resolve_archive_subdir(root, "alice/../../secret").is_err());
        assert!(resolve_archive_subdir(root, "").is_err());
        let ok = resolve_archive_subdir(root, "alice/2026-12-10_1001").expect("valid subdir");
        assert_eq!(ok, root.join("alice/2026-12-10_1001"));
    }
}
