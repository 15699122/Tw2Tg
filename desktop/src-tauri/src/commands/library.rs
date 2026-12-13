use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::State;
use xarchive_storage::{
    ArchiveCompleteness, ArchiveCompletenessOptions, ArchivedLibraryCard, ArchivedLibraryDetail,
    ArchivedLibraryFilter, ArchivedLibraryMediaItem, CompletenessIssue, FileStore,
    KnownBatchAccount, TelegramLibraryFilter, evaluate_archive_completeness,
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
}
