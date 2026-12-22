use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::State;
use xarchive_storage::{
    ArchiveCompleteness, ArchiveCompletenessOptions, ArchivedLibraryCard, ArchivedLibraryDetail,
    ArchivedLibraryFilter, ArchivedLibraryMediaItem, CompletenessIssue, FileStore,
    KnownBatchAccount, LibraryStorageStats, TelegramLibraryFilter, evaluate_archive_completeness,
};

use crate::RuntimeState;

use super::open_batch_database;

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct LibraryQueryRequest {
    pub query: Option<String>,
    pub username: Option<String>,
    pub tag: Option<String>,
    pub tags: Option<Vec<String>>,
    pub media_kind: Option<String>,
    pub since: Option<String>,
    pub until: Option<String>,
    pub telegram_status: Option<TelegramLibraryFilter>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct LibraryMediaView {
    #[serde(flatten)]
    pub item: ArchivedLibraryMediaItem,
    pub full_path: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct LibraryDetailView {
    #[serde(flatten)]
    pub card: ArchivedLibraryCard,
    pub preview_path: Option<String>,
    pub telegram_message_link: Option<String>,
    pub media: Vec<LibraryMediaView>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct LibraryItemView {
    #[serde(flatten)]
    pub card: ArchivedLibraryCard,
    pub preview_path: Option<String>,
    pub telegram_message_link: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct LibraryPageView {
    pub items: Vec<LibraryItemView>,
    pub total: u64,
    pub limit: u32,
    pub offset: u32,
    pub telegram_unsent_count: u64,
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

fn resolve_existing_archive_subdir(
    archive_root: &Path,
    relative_dir: &str,
) -> Result<PathBuf, String> {
    let target = resolve_archive_subdir(archive_root, relative_dir)?;
    if !target.exists() {
        return Err(format!(
            "archive folder does not exist: {}",
            target.display()
        ));
    }
    let canonical_root = std::fs::canonicalize(archive_root)
        .map_err(|error| format!("failed to resolve archive root: {error}"))?;
    let canonical_target = std::fs::canonicalize(&target)
        .map_err(|error| format!("failed to resolve archive folder: {error}"))?;
    if !canonical_target.starts_with(&canonical_root) {
        return Err("archive directory escapes archive root via symlink or junction".to_owned());
    }
    Ok(canonical_target)
}

/// Grant the WebView `asset:` protocol read access to exactly the archive root
/// (recursive). Media paths are additionally validated against the root before
/// they reach the frontend, so the scope never exceeds the archive tree.
fn allow_archive_assets(app: &tauri::AppHandle, archive_root: &Path) {
    use tauri::Manager;
    let root = std::fs::canonicalize(archive_root).unwrap_or_else(|_| archive_root.to_path_buf());
    let _ = app.asset_protocol_scope().allow_directory(root, true);
}

#[tauri::command]
pub(crate) fn list_archived_library(
    request: Option<LibraryQueryRequest>,
    app: tauri::AppHandle,
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<LibraryPageView, String> {
    let req = request.unwrap_or_default();
    let (archive_root, database, bot_identity, chat_id) = {
        let guard = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        let root = guard.download_root.clone();
        let db = open_batch_database(&guard)?;
        let active_bot = db
            .active_telegram_credential_generation()
            .ok()
            .flatten()
            .map(|(_, identity, _)| identity);
        let active_chat = {
            let c = guard.config.telegram.chat_id.trim();
            if c.is_empty() {
                None
            } else {
                Some(c.to_owned())
            }
        };
        (root, db, active_bot, active_chat)
    };
    allow_archive_assets(&app, &archive_root);

    let page = database
        .query_archived_library(&ArchivedLibraryFilter {
            query: req.query,
            username: req.username,
            tag: req.tag,
            tags: req.tags.unwrap_or_default(),
            media_kind: req.media_kind,
            since: req.since,
            until: req.until,
            telegram_status: req.telegram_status,
            telegram_bot_identity: bot_identity,
            telegram_chat_id: chat_id,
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
            let telegram_message_link = card
                .telegram_chat_id
                .as_deref()
                .zip(card.telegram_message_id.as_deref())
                .and_then(|(chat_id, msg_id)| xarchive_telegram::message_link(chat_id, msg_id));
            LibraryItemView {
                card,
                preview_path,
                telegram_message_link,
            }
        })
        .collect();

    Ok(LibraryPageView {
        items,
        total: page.total,
        limit: page.limit,
        offset: page.offset,
        telegram_unsent_count: page.telegram_unsent_count,
    })
}

#[tauri::command]
pub(crate) fn get_archived_tweet_detail(
    tweet_id: String,
    app: tauri::AppHandle,
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<Option<LibraryDetailView>, String> {
    let (archive_root, database) = {
        let guard = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        let root = guard.download_root.clone();
        let db = open_batch_database(&guard)?;
        (root, db)
    };
    allow_archive_assets(&app, &archive_root);
    let Some(detail) = database
        .get_archived_tweet_detail(tweet_id.trim())
        .map_err(|error| error.to_string())?
    else {
        return Ok(None);
    };
    Ok(Some(to_detail_view(&archive_root, detail)))
}

fn to_detail_view(archive_root: &Path, detail: ArchivedLibraryDetail) -> LibraryDetailView {
    let dir = resolve_archive_subdir(archive_root, &detail.card.archive_directory).ok();
    let preview_path = detail
        .card
        .preview_relative_path
        .as_deref()
        .and_then(|rel| {
            let full = resolve_archive_subdir(dir.as_ref()?, rel).ok()?;
            full.is_file().then(|| full.to_string_lossy().into_owned())
        });
    let media = detail
        .media
        .into_iter()
        .map(|item| {
            let full_path = dir.as_ref().and_then(|base| {
                let full = resolve_archive_subdir(base, &item.relative_path).ok()?;
                full.is_file().then(|| full.to_string_lossy().into_owned())
            });
            LibraryMediaView { item, full_path }
        })
        .collect();
    let telegram_message_link = detail
        .card
        .telegram_chat_id
        .as_deref()
        .zip(detail.card.telegram_message_id.as_deref())
        .and_then(|(chat_id, msg_id)| xarchive_telegram::message_link(chat_id, msg_id));
    LibraryDetailView {
        card: detail.card,
        preview_path,
        telegram_message_link,
        media,
    }
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct LibraryQuotedView {
    pub tweet_id: String,
    pub detail: Option<LibraryDetailView>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct LibraryContextView {
    pub ancestors: Vec<LibraryDetailView>,
    pub missing_ancestor_id: Option<String>,
    pub replies: Vec<LibraryDetailView>,
    pub quoted: Option<LibraryQuotedView>,
}

#[tauri::command]
pub(crate) fn get_archived_tweet_context(
    tweet_id: String,
    app: tauri::AppHandle,
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<Option<LibraryContextView>, String> {
    let (archive_root, database) = {
        let guard = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        (guard.download_root.clone(), open_batch_database(&guard)?)
    };
    allow_archive_assets(&app, &archive_root);
    let Some(context) = database
        .get_archived_tweet_context(tweet_id.trim())
        .map_err(|error| error.to_string())?
    else {
        return Ok(None);
    };
    let view = |detail| to_detail_view(&archive_root, detail);
    Ok(Some(LibraryContextView {
        ancestors: context.ancestors.into_iter().map(view).collect(),
        missing_ancestor_id: context.missing_ancestor_id,
        replies: context.replies.into_iter().map(view).collect(),
        quoted: context.quoted.map(|quoted| LibraryQuotedView {
            tweet_id: quoted.tweet_id,
            detail: quoted.detail.map(view),
        }),
    }))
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
    let target = resolve_existing_archive_subdir(&archive_root, &archive_directory)?;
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

#[derive(Debug, Clone, Default, Serialize)]
pub(crate) struct LibraryPurgePreview {
    pub min_age_days: u32,
    pub cutoff_iso: String,
    pub eligible_tweets: u64,
    pub existing_files: u64,
    pub reclaimable_bytes: u64,
    pub skipped_unsafe_paths: u64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub(crate) struct LibraryPurgeResult {
    pub min_age_days: u32,
    pub purged_tweets: u64,
    pub deleted_files: u64,
    pub freed_bytes: u64,
    pub skipped_tweets: u64,
    pub skipped_unsafe_paths: u64,
}

fn compute_purge_cutoff_iso(min_age_days: u32, now_iso: &str) -> Result<String, String> {
    let now_epoch = crate::clock::parse_epoch_seconds(now_iso)
        .ok_or_else(|| format!("invalid system timestamp: {now_iso}"))?;
    let seconds = i64::from(min_age_days).saturating_mul(86_400);
    Ok(crate::clock::format_epoch_seconds(
        now_epoch.saturating_sub(seconds),
    ))
}

fn resolve_candidate_media_path(
    files: &FileStore,
    archive_dir: &str,
    rel_path: &str,
) -> Option<PathBuf> {
    let trimmed = rel_path.trim();
    if trimmed.is_empty() {
        return None;
    }
    let rel = Path::new(trimmed);
    if let Ok(resolved) = files.resolve_archive_file_within(rel) {
        return Some(resolved);
    }
    // Some records store `media_path` relative to `archive_directory` rather
    // than `archive_root`; fall back to joining `archive_directory` while still
    // enforcing `FileStore::resolve_archive_file_within`.
    let joined = Path::new(archive_dir.trim()).join(rel);
    files.resolve_archive_file_within(&joined).ok()
}

pub(crate) fn preview_library_purge_at(
    database: &xarchive_storage::Database,
    archive_root: &Path,
    min_age_days: u32,
    cutoff_iso: &str,
) -> Result<LibraryPurgePreview, String> {
    let files = FileStore::new(archive_root).map_err(|error| error.to_string())?;
    let candidates = database
        .list_purgeable_confirmed_tweets(cutoff_iso)
        .map_err(|error| error.to_string())?;
    let link_groups: Vec<String> = {
        let mut set = std::collections::BTreeSet::new();
        for candidate in &candidates {
            for item in &candidate.media_items {
                if let Some(group) = item.content_link_group.as_deref() {
                    set.insert(group.to_owned());
                }
            }
        }
        set.into_iter().collect()
    };
    let total_refs_by_group = database
        .count_unpurged_refs_by_link_group(&link_groups)
        .map_err(|error| error.to_string())?;
    let mut batch_group_counts: std::collections::HashMap<String, u64> =
        std::collections::HashMap::new();
    let mut batch_group_sizes: std::collections::HashMap<String, u64> =
        std::collections::HashMap::new();

    let mut preview = LibraryPurgePreview {
        min_age_days,
        cutoff_iso: cutoff_iso.to_owned(),
        ..LibraryPurgePreview::default()
    };
    for candidate in candidates {
        let mut tweet_files = 0_u64;
        for item in &candidate.media_items {
            let trimmed = item.relative_path.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some(canonical_file) =
                resolve_candidate_media_path(&files, &candidate.archive_directory, trimmed)
            {
                if let Ok(meta) = std::fs::metadata(&canonical_file) {
                    tweet_files += 1;
                    let file_size = meta.len();
                    if let Some(group) = item.content_link_group.as_deref() {
                        *batch_group_counts.entry(group.to_owned()).or_insert(0) += 1;
                        batch_group_sizes
                            .entry(group.to_owned())
                            .and_modify(|existing| *existing = (*existing).max(file_size))
                            .or_insert(file_size);
                    } else {
                        preview.reclaimable_bytes =
                            preview.reclaimable_bytes.saturating_add(file_size);
                    }
                }
            } else {
                let raw = archive_root.join(trimmed);
                let joined = archive_root
                    .join(candidate.archive_directory.trim())
                    .join(trimmed);
                if raw.exists() || joined.exists() || trimmed.contains("..") {
                    preview.skipped_unsafe_paths += 1;
                }
            }
        }
        if tweet_files > 0 {
            preview.eligible_tweets += 1;
            preview.existing_files += tweet_files;
        }
    }
    for (group, batch_count) in batch_group_counts {
        let total_refs = total_refs_by_group.get(&group).copied().unwrap_or(0);
        if total_refs > 0 && batch_count >= total_refs {
            let group_size = batch_group_sizes.get(&group).copied().unwrap_or(0);
            preview.reclaimable_bytes = preview.reclaimable_bytes.saturating_add(group_size);
        }
    }
    Ok(preview)
}

pub(crate) fn execute_library_purge_at(
    database: &xarchive_storage::Database,
    archive_root: &Path,
    min_age_days: u32,
    cutoff_iso: &str,
    now_iso: &str,
) -> Result<LibraryPurgeResult, String> {
    let files = FileStore::new(archive_root).map_err(|error| error.to_string())?;
    let candidates = database
        .list_purgeable_confirmed_tweets(cutoff_iso)
        .map_err(|error| error.to_string())?;
    let link_groups: Vec<String> = {
        let mut set = std::collections::BTreeSet::new();
        for candidate in &candidates {
            for item in &candidate.media_items {
                if let Some(group) = item.content_link_group.as_deref() {
                    set.insert(group.to_owned());
                }
            }
        }
        set.into_iter().collect()
    };
    let total_refs_by_group = database
        .count_unpurged_refs_by_link_group(&link_groups)
        .map_err(|error| error.to_string())?;
    let mut batch_group_counts: std::collections::HashMap<String, u64> =
        std::collections::HashMap::new();
    let mut batch_group_sizes: std::collections::HashMap<String, u64> =
        std::collections::HashMap::new();

    let mut result = LibraryPurgeResult {
        min_age_days,
        ..LibraryPurgeResult::default()
    };
    for candidate in candidates {
        let mut deleted_for_tweet = 0_u64;
        for item in &candidate.media_items {
            let trimmed = item.relative_path.trim();
            if trimmed.is_empty() {
                continue;
            }
            match resolve_candidate_media_path(&files, &candidate.archive_directory, trimmed) {
                Some(canonical_file) => {
                    let size = std::fs::metadata(&canonical_file)
                        .map(|meta| meta.len())
                        .unwrap_or(0);
                    if std::fs::remove_file(&canonical_file).is_ok() {
                        deleted_for_tweet += 1;
                        if let Some(group) = item.content_link_group.as_deref() {
                            *batch_group_counts.entry(group.to_owned()).or_insert(0) += 1;
                            batch_group_sizes
                                .entry(group.to_owned())
                                .and_modify(|existing| *existing = (*existing).max(size))
                                .or_insert(size);
                        } else {
                            result.freed_bytes = result.freed_bytes.saturating_add(size);
                        }
                    }
                }
                None => {
                    let raw = archive_root.join(trimmed);
                    let joined = archive_root
                        .join(candidate.archive_directory.trim())
                        .join(trimmed);
                    if raw.exists() || joined.exists() || trimmed.contains("..") {
                        result.skipped_unsafe_paths += 1;
                    }
                }
            }
        }
        if deleted_for_tweet > 0 {
            // Strictly match `telegram_send::runner::purge_confirmed_tweet_local_media`:
            // only mark `tweets.local_media_purged_at`; never alter `media_assets.local_state`
            // or delete non-empty directories containing thumbnails/metadata.
            let _ = database.mark_tweet_local_media_purged(candidate.tweet_row_id, now_iso);
            result.purged_tweets += 1;
            result.deleted_files += deleted_for_tweet;
        } else {
            result.skipped_tweets += 1;
        }
    }
    for (group, batch_count) in batch_group_counts {
        let total_refs = total_refs_by_group.get(&group).copied().unwrap_or(0);
        if total_refs > 0 && batch_count >= total_refs {
            let group_size = batch_group_sizes.get(&group).copied().unwrap_or(0);
            result.freed_bytes = result.freed_bytes.saturating_add(group_size);
        }
    }
    Ok(result)
}

#[tauri::command]
pub(crate) fn get_library_storage_stats(
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<LibraryStorageStats, String> {
    let database = {
        let guard = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        open_batch_database(&guard)?
    };
    database
        .library_storage_stats()
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) fn preview_library_purge(
    min_age_days: Option<u32>,
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<LibraryPurgePreview, String> {
    let days = min_age_days.unwrap_or(30);
    let now = crate::clock::now_iso();
    let cutoff = compute_purge_cutoff_iso(days, &now)?;
    let (archive_root, database) = {
        let guard = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        (guard.download_root.clone(), open_batch_database(&guard)?)
    };
    preview_library_purge_at(&database, &archive_root, days, &cutoff)
}

#[tauri::command]
pub(crate) fn execute_library_purge(
    min_age_days: Option<u32>,
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<LibraryPurgeResult, String> {
    let days = min_age_days.unwrap_or(30);
    let now = crate::clock::now_iso();
    let cutoff = compute_purge_cutoff_iso(days, &now)?;
    let (archive_root, database) = {
        let guard = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        (guard.download_root.clone(), open_batch_database(&guard)?)
    };
    execute_library_purge_at(&database, &archive_root, days, &cutoff, &now)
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

    #[test]
    fn detail_view_drops_media_paths_escaping_archive_root() {
        use super::to_detail_view;
        use xarchive_storage::{
            ArchivedLibraryCard, ArchivedLibraryDetail, ArchivedLibraryMediaItem,
        };

        let root =
            std::env::temp_dir().join(format!("xarchive-lib-view-test-{}", std::process::id()));
        let tweet_dir = root.join("alice/100");
        std::fs::create_dir_all(&tweet_dir).unwrap();
        std::fs::write(tweet_dir.join("01.jpg"), b"img").unwrap();

        let detail = ArchivedLibraryDetail {
            card: ArchivedLibraryCard {
                tweet_id: "100".into(),
                username: Some("alice".into()),
                display_name: None,
                text: None,
                created_at: None,
                archived_at: "now".into(),
                archive_directory: "alice/100".into(),
                media_count: 2,
                media_kinds: vec!["photo".into()],
                preview_relative_path: Some("01.jpg".into()),
                tags: vec![],
                telegram_delivery_state: None,
                telegram_message_id: None,
                telegram_chat_id: None,
                local_media_purged_at: None,
            },
            media: vec![
                ArchivedLibraryMediaItem {
                    media_index: 1,
                    media_type: "photo".into(),
                    relative_path: "01.jpg".into(),
                    sha256: None,
                    file_size: Some(3),
                },
                ArchivedLibraryMediaItem {
                    media_index: 2,
                    media_type: "photo".into(),
                    relative_path: "../secret.jpg".into(),
                    sha256: None,
                    file_size: Some(3),
                },
            ],
        };
        let view = to_detail_view(&root, detail);
        assert!(view.preview_path.is_some());
        assert!(view.media[0].full_path.is_some());
        assert!(view.media[1].full_path.is_none());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn rebuild_library_index_imports_tweet_json_and_is_idempotent() {
        let root =
            std::env::temp_dir().join(format!("xarchive-lib-rebuild-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let tweet_dir = root.join("Tweets/2088578911433073025");
        std::fs::create_dir_all(&tweet_dir).unwrap();
        std::fs::write(tweet_dir.join("01.jpg"), b"img").unwrap();
        std::fs::write(
            tweet_dir.join("tweet.json"),
            r#"{
              "schema_version": 1,
              "tweet_id": "2088578911433073025",
              "url": "https://x.com/i/status/2088578911433073025",
              "tweet_type": "post",
              "author": { "user_id": "1863983932351676416", "username": "alice", "display_name": "Alice" },
              "created_at": "2026-08-15 10:49:51",
              "text": "hello rebuilt",
              "media": [{
                "index": 1,
                "media_id": "media-01",
                "media_type": "photo",
                "file": "01.jpg",
                "mime_type": "image/jpeg",
                "size_bytes": 3,
                "sha256": "0000000000000000000000000000000000000000000000000000000000000000"
              }],
              "archived_at": "1797166545848",
              "reply_to": null
            }"#,
        )
        .unwrap();

        let db_path = root.join("test.sqlite");
        let database = xarchive_storage::Database::open(&db_path).unwrap();

        let first = super::rebuild_library_index_at(&database, &root).unwrap();
        assert_eq!(first.scanned, 1);
        assert_eq!(first.imported, 1);
        assert_eq!(first.skipped, 0);
        assert_eq!(first.failed, 0);

        let page = database
            .query_archived_library(&super::ArchivedLibraryFilter::default())
            .unwrap();
        assert_eq!(page.total, 1);
        assert_eq!(page.items[0].tweet_id, "2088578911433073025");
        assert_eq!(
            page.items[0].archive_directory,
            "Tweets/2088578911433073025"
        );

        let second = super::rebuild_library_index_at(&database, &root).unwrap();
        assert_eq!(second.scanned, 1);
        assert_eq!(second.imported, 0);
        assert_eq!(second.skipped, 1);
        assert_eq!(second.failed, 0);

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn library_purge_blocks_traversal_keeps_thumbnails_and_is_idempotent() {
        let root = std::env::temp_dir().join(format!(
            "xarchive-lib-purge-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let archive_root = root.join("archive");
        let tweet_dir = archive_root.join("alice/501");
        std::fs::create_dir_all(&tweet_dir).unwrap();
        let outside_secret = root.join("outside.jpg");
        std::fs::write(&outside_secret, b"keep-outside").unwrap();
        let orig_media = tweet_dir.join("01.jpg");
        std::fs::write(&orig_media, b"original-bytes").unwrap();
        let thumb_file = tweet_dir.join("01_thumb.jpg");
        std::fs::write(&thumb_file, b"thumb").unwrap();
        let tweet_json = tweet_dir.join("tweet.json");
        std::fs::write(&tweet_json, b"{}").unwrap();

        let db = xarchive_storage::Database::open_in_memory().unwrap();
        let user = db
            .upsert_user("1", Some("alice"), Some("Alice"), "now")
            .unwrap();
        let row = db
            .insert_tweet_for_user(
                "501",
                "https://x.com/alice/status/501",
                "post",
                "purge test",
                Some(user),
                "2026-10-01T00:00:00Z",
            )
            .unwrap();
        db.execute_batch(&format!(
            "UPDATE tweets SET archive_directory = 'alice/501', archived_at = '2026-10-01T00:00:00Z' WHERE id = {row};
             INSERT INTO media (tweet_id, media_index, media_type, relative_path, size_bytes, created_at, updated_at)
             VALUES ({row}, 1, 'photo', 'alice/501/01.jpg', 14, 'now', 'now'),
                    ({row}, 2, 'photo', '../outside.jpg', 12, 'now', 'now');
             INSERT INTO media_assets (tweet_id, media_index, media_type, local_rel_path, local_state, created_at, updated_at)
             VALUES ('501', 1, 'photo', 'alice/501/01.jpg', 'present', 'now', 'now');
             INSERT INTO tg_deliveries (tweet_id, media_asset_id, chat_id, message_id, upload_mode, delivery_state, source, sent_at)
             VALUES ('501', 1, '-1001', 77, 'photo', 'active', 'bot_push', '2026-10-02T00:00:00Z');"
        ))
        .unwrap();

        let preview =
            super::preview_library_purge_at(&db, &archive_root, 30, "2026-11-21T00:00:00Z")
                .unwrap();
        assert_eq!(preview.eligible_tweets, 1);
        assert_eq!(preview.existing_files, 1);
        assert_eq!(preview.reclaimable_bytes, 14);
        assert_eq!(preview.skipped_unsafe_paths, 1);
        assert!(orig_media.exists(), "dry-run must not delete files");

        let exec = super::execute_library_purge_at(
            &db,
            &archive_root,
            30,
            "2026-11-21T00:00:00Z",
            "2026-12-21T00:00:00Z",
        )
        .unwrap();
        assert_eq!(exec.purged_tweets, 1);
        assert_eq!(exec.deleted_files, 1);
        assert_eq!(exec.freed_bytes, 14);
        assert_eq!(exec.skipped_unsafe_paths, 1);
        assert!(!orig_media.exists(), "original media deleted");
        assert!(
            outside_secret.exists(),
            "outside path must never be deleted"
        );
        assert!(thumb_file.exists(), "thumbnail must be preserved");
        assert!(tweet_json.exists(), "metadata file must be preserved");

        // Strictly matches runner.rs: local_media_purged_at updated, media_assets.local_state unchanged.
        let detail = db.get_archived_tweet_detail("501").unwrap().unwrap();
        assert_eq!(
            detail.card.local_media_purged_at.as_deref(),
            Some("2026-12-21T00:00:00Z")
        );
        let asset = db.list_media_assets_for_tweet("501").unwrap();
        assert_eq!(asset[0].local_state, "present");

        // Idempotent second run.
        let second = super::execute_library_purge_at(
            &db,
            &archive_root,
            30,
            "2026-11-21T00:00:00Z",
            "2026-12-21T00:01:00Z",
        )
        .unwrap();
        assert_eq!(second.purged_tweets, 0);
        assert_eq!(second.deleted_files, 0);
        assert_eq!(second.freed_bytes, 0);

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn library_purge_accounts_for_shared_hard_links() {
        let root = std::env::temp_dir().join(format!(
            "xarchive-purge-dedup-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let archive_root = root.join("archive");
        let dir_a = archive_root.join("alice/601");
        let dir_b = archive_root.join("bob/602");
        std::fs::create_dir_all(&dir_a).unwrap();
        std::fs::create_dir_all(&dir_b).unwrap();
        let bytes = b"shared-hardlink-bytes";
        let len = bytes.len() as u64;
        let file_a = dir_a.join("01.jpg");
        let file_b = dir_b.join("01.jpg");
        std::fs::write(&file_a, bytes).unwrap();
        std::fs::hard_link(&file_a, &file_b).unwrap();

        let db = xarchive_storage::Database::open_in_memory().unwrap();
        let user_a = db
            .upsert_user("1", Some("alice"), Some("Alice"), "now")
            .unwrap();
        let user_b = db
            .upsert_user("2", Some("bob"), Some("Bob"), "now")
            .unwrap();
        let row_a = db
            .insert_tweet_for_user(
                "601",
                "https://x.com/alice/status/601",
                "post",
                "dedup a",
                Some(user_a),
                "2026-10-01T00:00:00Z",
            )
            .unwrap();
        let row_b = db
            .insert_tweet_for_user(
                "602",
                "https://x.com/bob/status/602",
                "post",
                "dedup b",
                Some(user_b),
                "2026-11-10T00:00:00Z",
            )
            .unwrap();
        db.execute_batch(&format!(
            "UPDATE tweets SET archive_directory = 'alice/601', archived_at = '2026-10-01T00:00:00Z' WHERE id = {row_a};
             UPDATE tweets SET archive_directory = 'bob/602', archived_at = '2026-11-10T00:00:00Z' WHERE id = {row_b};
             INSERT INTO media (tweet_id, media_index, media_type, relative_path, size_bytes, content_link_group, created_at, updated_at)
             VALUES ({row_a}, 1, 'photo', 'alice/601/01.jpg', {len}, 'hl:test', 'now', 'now'),
                    ({row_b}, 1, 'photo', 'bob/602/01.jpg', {len}, 'hl:test', 'now', 'now');
             INSERT INTO media_assets (tweet_id, media_index, media_type, local_rel_path, local_state, created_at, updated_at)
             VALUES ('601', 1, 'photo', 'alice/601/01.jpg', 'present', 'now', 'now'),
                    ('602', 1, 'photo', 'bob/602/01.jpg', 'present', 'now', 'now');
             INSERT INTO tg_deliveries (tweet_id, media_asset_id, chat_id, message_id, upload_mode, delivery_state, source, sent_at)
             VALUES ('601', 1, '-1001', 10, 'photo', 'active', 'bot_push', '2026-10-02T00:00:00Z'),
                    ('602', 2, '-1001', 11, 'photo', 'active', 'bot_push', '2026-11-15T00:00:00Z');"
        ))
        .unwrap();

        // Purge only A (cutoff before B's sent_at): directory entry removed, 0 physical bytes freed, B intact.
        let preview_a =
            super::preview_library_purge_at(&db, &archive_root, 30, "2026-10-15T00:00:00Z")
                .unwrap();
        assert_eq!(preview_a.eligible_tweets, 1);
        assert_eq!(preview_a.existing_files, 1);
        assert_eq!(preview_a.reclaimable_bytes, 0);

        let exec_a = super::execute_library_purge_at(
            &db,
            &archive_root,
            30,
            "2026-10-15T00:00:00Z",
            "2026-12-01T00:00:00Z",
        )
        .unwrap();
        assert_eq!(exec_a.purged_tweets, 1);
        assert_eq!(exec_a.deleted_files, 1);
        assert_eq!(exec_a.freed_bytes, 0);
        assert!(!file_a.exists());
        assert!(file_b.exists());
        assert_eq!(std::fs::read(&file_b).unwrap(), bytes);

        // Purge B (last remaining unpurged reference): physical bytes counted once.
        let preview_b =
            super::preview_library_purge_at(&db, &archive_root, 30, "2026-12-01T00:00:00Z")
                .unwrap();
        assert_eq!(preview_b.eligible_tweets, 1);
        assert_eq!(preview_b.existing_files, 1);
        assert_eq!(preview_b.reclaimable_bytes, len);

        let exec_b = super::execute_library_purge_at(
            &db,
            &archive_root,
            30,
            "2026-12-01T00:00:00Z",
            "2026-12-20T00:00:00Z",
        )
        .unwrap();
        assert_eq!(exec_b.purged_tweets, 1);
        assert_eq!(exec_b.deleted_files, 1);
        assert_eq!(exec_b.freed_bytes, len);
        assert!(!file_b.exists());

        // Second run is idempotent.
        let again = super::execute_library_purge_at(
            &db,
            &archive_root,
            30,
            "2026-12-01T00:00:00Z",
            "2026-12-21T00:00:00Z",
        )
        .unwrap();
        assert_eq!(again.purged_tweets, 0);
        assert_eq!(again.deleted_files, 0);
        assert_eq!(again.freed_bytes, 0);

        let _ = std::fs::remove_dir_all(root);
    }
}
