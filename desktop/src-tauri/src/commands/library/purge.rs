use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;
use tauri::State;
use xarchive_storage::{FileStore, LibraryStorageStats};

use crate::RuntimeState;
use crate::commands::open_batch_database;

#[derive(Debug, Clone, Default, Serialize, ts_rs::TS)]
pub(crate) struct LibraryPurgePreview {
    pub min_age_days: u32,
    pub cutoff_iso: String,
    #[ts(type = "number")]
    pub eligible_tweets: u64,
    #[ts(type = "number")]
    pub existing_files: u64,
    #[ts(type = "number")]
    pub reclaimable_bytes: u64,
    #[ts(type = "number")]
    pub skipped_unsafe_paths: u64,
}

#[derive(Debug, Clone, Default, Serialize, ts_rs::TS)]
pub(crate) struct LibraryPurgeResult {
    pub min_age_days: u32,
    #[ts(type = "number")]
    pub purged_tweets: u64,
    #[ts(type = "number")]
    pub deleted_files: u64,
    #[ts(type = "number")]
    pub freed_bytes: u64,
    #[ts(type = "number")]
    pub skipped_tweets: u64,
    #[ts(type = "number")]
    pub skipped_unsafe_paths: u64,
}

#[derive(Debug, Clone, Default, Serialize, ts_rs::TS)]
pub(crate) struct LibraryDeleteResult {
    #[ts(type = "number")]
    pub deleted_tweets: u64,
    #[ts(type = "number")]
    pub deleted_directories: u64,
    #[ts(type = "number")]
    pub missing_directories: u64,
    #[ts(type = "number")]
    pub skipped_unsafe_paths: u64,
    #[ts(type = "number")]
    pub failed_directories: u64,
}

pub(super) fn compute_purge_cutoff_iso(min_age_days: u32, now_iso: &str) -> Result<String, String> {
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

pub(crate) fn delete_archived_tweets_at(
    database: &xarchive_storage::Database,
    archive_root: &Path,
    tweet_ids: &[String],
    delete_local_files: bool,
) -> Result<LibraryDeleteResult, String> {
    let deleted = database
        .delete_archived_tweets(tweet_ids)
        .map_err(|error| error.to_string())?;
    let mut result = LibraryDeleteResult {
        deleted_tweets: deleted.len() as u64,
        ..LibraryDeleteResult::default()
    };
    if !delete_local_files {
        return Ok(result);
    }

    let canonical_root = std::fs::canonicalize(archive_root).ok();
    for entry in deleted {
        let Some(relative_dir) = entry
            .archive_directory
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        else {
            continue;
        };
        let resolved_unchecked = match super::resolve_archive_subdir(archive_root, relative_dir) {
            Ok(path) => path,
            Err(_) => {
                result.skipped_unsafe_paths += 1;
                continue;
            }
        };
        if !resolved_unchecked.exists() {
            result.missing_directories += 1;
            continue;
        }
        let canonical_target =
            match super::resolve_existing_archive_subdir(archive_root, relative_dir) {
                Ok(path) => path,
                Err(_) => {
                    result.skipped_unsafe_paths += 1;
                    continue;
                }
            };
        if canonical_root.as_deref() == Some(canonical_target.as_path())
            || !canonical_target.is_dir()
        {
            result.skipped_unsafe_paths += 1;
            continue;
        }
        match std::fs::remove_dir_all(&canonical_target) {
            Ok(()) => result.deleted_directories += 1,
            Err(_) => result.failed_directories += 1,
        }
    }
    Ok(result)
}

#[tauri::command]
pub(crate) fn delete_archived_tweets(
    tweet_ids: Vec<String>,
    delete_local_files: Option<bool>,
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<LibraryDeleteResult, String> {
    let (archive_root, database) = {
        let guard = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        (guard.download_root.clone(), open_batch_database(&guard)?)
    };
    delete_archived_tweets_at(
        &database,
        &archive_root,
        &tweet_ids,
        delete_local_files.unwrap_or(false),
    )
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
