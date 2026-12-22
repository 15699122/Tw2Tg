use std::path::Path;
use std::sync::Mutex;

use serde::Serialize;
use tauri::State;
use xarchive_storage::{ArchivedLibraryDetail, ArchivedLibraryFilter, KnownBatchAccount};

use crate::RuntimeState;
use crate::commands::open_batch_database;

use super::{
    LibraryDetailView, LibraryItemView, LibraryMediaView, LibraryPageView, LibraryQueryRequest,
    allow_archive_assets, resolve_archive_subdir, resolve_existing_archive_subdir,
};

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

pub(super) fn to_detail_view(
    archive_root: &Path,
    detail: ArchivedLibraryDetail,
) -> LibraryDetailView {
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
