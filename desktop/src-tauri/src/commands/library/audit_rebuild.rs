use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;
use tauri::State;
use xarchive_storage::{
    ArchiveCompleteness, ArchiveCompletenessOptions, ArchivedLibraryFilter, CompletenessIssue,
    FileStore, evaluate_archive_completeness,
};

use crate::RuntimeState;
use crate::commands::open_batch_database;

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
    pub total: u64,
    pub offset: u32,
    pub has_more: bool,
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
pub(crate) fn audit_archive_completeness(
    deep: Option<bool>,
    limit: Option<u32>,
    offset: Option<u32>,
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<ArchiveAuditReport, String> {
    let deep_mode = deep.unwrap_or(false);
    let page_limit = limit.unwrap_or(50).clamp(1, 100);
    let page_offset = offset.unwrap_or(0);
    let (archive_root, database) = {
        let guard = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        (guard.download_root.clone(), open_batch_database(&guard)?)
    };
    let page = database
        .query_archived_library(&ArchivedLibraryFilter {
            limit: page_limit,
            offset: page_offset,
            ..Default::default()
        })
        .map_err(|error| error.to_string())?;
    let total = page.total;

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

    let has_more = u64::from(page_offset) + scanned < total;
    Ok(ArchiveAuditReport {
        scanned,
        complete,
        total,
        offset: page_offset,
        has_more,
        deep: deep_mode,
        incomplete,
    })
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct LibraryRebuildReport {
    pub scanned: u64,
    pub imported: u64,
    pub skipped: u64,
    pub failed: u64,
    pub errors: Vec<String>,
}

fn collect_tweet_json_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            continue;
        }
        let path = entry.path();
        if file_type.is_dir() {
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            if name_str == "_staging"
                || name_str == xarchive_core::ARCHIVE_MIGRATION_DIR
                || name_str.starts_with('.')
            {
                continue;
            }
            collect_tweet_json_files(&path, out);
        } else if file_type.is_file() && entry.file_name().to_string_lossy() == "tweet.json" {
            out.push(path);
        }
    }
}

pub(crate) fn rebuild_library_index_at(
    database: &xarchive_storage::Database,
    archive_root: &Path,
) -> Result<LibraryRebuildReport, String> {
    if !archive_root.exists() {
        return Err(format!(
            "archive directory does not exist: {}",
            archive_root.display()
        ));
    }
    let scan_root = {
        let tweets_dir = archive_root.join("Tweets");
        if tweets_dir.is_dir() {
            tweets_dir
        } else {
            archive_root.to_path_buf()
        }
    };
    let mut files = Vec::new();
    collect_tweet_json_files(&scan_root, &mut files);
    files.sort();

    let mut report = LibraryRebuildReport {
        scanned: files.len() as u64,
        imported: 0,
        skipped: 0,
        failed: 0,
        errors: Vec::new(),
    };

    for json_path in files {
        let Some(tweet_dir) = json_path.parent() else {
            report.failed += 1;
            continue;
        };
        let Ok(rel_path) = tweet_dir.strip_prefix(archive_root) else {
            report.failed += 1;
            continue;
        };
        let relative_dir = rel_path.to_string_lossy().replace('\\', "/");

        let raw = match std::fs::read_to_string(&json_path) {
            Ok(content) => content,
            Err(error) => {
                report.failed += 1;
                if report.errors.len() < 20 {
                    report
                        .errors
                        .push(format!("{}: read failed: {error}", json_path.display()));
                }
                continue;
            }
        };
        let metadata: xarchive_core::ArchiveMetadata = match serde_json::from_str(&raw) {
            Ok(parsed) => parsed,
            Err(error) => {
                report.failed += 1;
                if report.errors.len() < 20 {
                    report.errors.push(format!(
                        "{}: invalid tweet.json: {error}",
                        json_path.display()
                    ));
                }
                continue;
            }
        };

        let already_indexed = database
            .tweet_archive_facts(&metadata.tweet_id)
            .ok()
            .flatten()
            .is_some();
        if already_indexed {
            report.skipped += 1;
            continue;
        }

        let now = if metadata.archived_at.trim().is_empty() {
            "0".to_owned()
        } else {
            metadata.archived_at.clone()
        };
        let user_row_id = metadata
            .author
            .user_id
            .as_deref()
            .filter(|id| !id.trim().is_empty())
            .and_then(|user_id| {
                database
                    .upsert_user(
                        user_id,
                        metadata
                            .author
                            .username
                            .as_deref()
                            .filter(|v| !v.trim().is_empty()),
                        metadata
                            .author
                            .display_name
                            .as_deref()
                            .filter(|v| !v.trim().is_empty()),
                        &now,
                    )
                    .ok()
            });

        let tweet_row_id = match database.insert_tweet_for_user(
            &metadata.tweet_id,
            &metadata.url,
            &metadata.tweet_type,
            &metadata.text,
            user_row_id,
            &now,
        ) {
            Ok(id) => id,
            Err(error) => {
                report.failed += 1;
                if report.errors.len() < 20 {
                    report.errors.push(format!(
                        "{}: insert tweet failed: {error}",
                        metadata.tweet_id
                    ));
                }
                continue;
            }
        };

        if let Err(error) = database.update_tweet_metadata(tweet_row_id, &metadata, &relative_dir) {
            report.failed += 1;
            if report.errors.len() < 20 {
                report.errors.push(format!(
                    "{}: update metadata failed: {error}",
                    metadata.tweet_id
                ));
            }
            continue;
        }

        for media in &metadata.media {
            let _ = database.insert_media(tweet_row_id, media, &now);
        }
        report.imported += 1;
    }

    Ok(report)
}

#[tauri::command]
pub(crate) fn rebuild_library_index_from_archive(
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<LibraryRebuildReport, String> {
    let (archive_root, database) = {
        let guard = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        (guard.download_root.clone(), open_batch_database(&guard)?)
    };
    rebuild_library_index_at(&database, &archive_root)
}
