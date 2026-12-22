use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use xarchive_storage::{ArchivedLibraryCard, ArchivedLibraryMediaItem, TelegramLibraryFilter};

mod audit_rebuild;
mod browse;
mod purge;
#[cfg(test)]
mod tests;

pub(crate) use audit_rebuild::*;
pub(crate) use browse::*;
pub(crate) use purge::*;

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

pub(super) fn resolve_archive_subdir(
    archive_root: &Path,
    relative_dir: &str,
) -> Result<PathBuf, String> {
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

pub(super) fn resolve_existing_archive_subdir(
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
pub(super) fn allow_archive_assets(app: &tauri::AppHandle, archive_root: &Path) {
    use tauri::Manager;
    let root = std::fs::canonicalize(archive_root).unwrap_or_else(|_| archive_root.to_path_buf());
    let _ = app.asset_protocol_scope().allow_directory(root, true);
}
