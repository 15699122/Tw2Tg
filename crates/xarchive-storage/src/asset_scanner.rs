//! Download directory scanner and `media_assets` rebuilder.
//!
//! Responsibilities:
//! - Normalize local media paths to POSIX relative paths (`/` separated, no
//!   drive prefix, no leading `/`, no `..` traversal) across Windows & Linux.
//! - Fast, non-blocking scan of `<archive_root>` + existing SQLite `media`
//!   rows to populate/refresh `media_assets` (`present` | `missing` | `corrupted`)
//!   and `tweets.expected_media_count` **without** computing SHA-256 digests.
//! - Idempotent repeated execution via `UPSERT(tweet_id, media_index)` that
//!   preserves existing `sha256` when `file_size` is unchanged.
//! - Standalone lazy SHA-256 helper (`compute_media_asset_sha256_lazy`) for
//!   on-demand background backfill.

use std::collections::HashMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{
    Database, FileStore, LOCAL_STATE_CORRUPTED, LOCAL_STATE_MISSING, LOCAL_STATE_PRESENT,
    StorageError, UpsertMediaAsset,
};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssetScanReport {
    pub tweets_scanned: usize,
    pub assets_upserted: usize,
    pub present_count: usize,
    pub missing_count: usize,
    pub corrupted_count: usize,
}

/// Normalize a relative path string (Windows or POSIX) into a clean POSIX
/// relative path with `/` separators, no drive prefix, no leading `/`, and no
/// `..` traversal.
pub fn normalize_rel_path_str(raw: &str) -> Result<String, StorageError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(StorageError::InvalidPath);
    }
    let replaced = trimmed.replace('\\', "/");
    // Reject Windows drive letters (e.g. `C:/...` or `C:...`) and UNC paths.
    if replaced.starts_with("//") {
        return Err(StorageError::InvalidPath);
    }
    let bytes = replaced.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Err(StorageError::InvalidPath);
    }

    let mut segments = Vec::new();
    for segment in replaced.split('/') {
        if segment.is_empty() || segment == "." {
            continue;
        }
        if segment == ".." || segment.contains(':') {
            return Err(StorageError::InvalidPath);
        }
        segments.push(segment);
    }
    if segments.is_empty() {
        return Err(StorageError::InvalidPath);
    }
    Ok(segments.join("/"))
}

/// Normalize a `Path` relative to the download root into a POSIX relative path.
pub fn normalize_rel_path(path: &Path) -> Result<String, StorageError> {
    if path.is_absolute() {
        return Err(StorageError::InvalidPath);
    }
    for component in path.components() {
        if matches!(
            component,
            Component::Prefix(_) | Component::RootDir | Component::ParentDir
        ) {
            return Err(StorageError::InvalidPath);
        }
    }
    normalize_rel_path_str(&path.to_string_lossy())
}

/// Safely resolve a normalized POSIX `local_rel_path` under `archive_root`.
pub fn resolve_asset_path(
    archive_root: &Path,
    local_rel_path: &str,
) -> Result<PathBuf, StorageError> {
    let normalized = normalize_rel_path_str(local_rel_path)?;
    let mut full = archive_root.to_path_buf();
    for segment in normalized.split('/') {
        full.push(segment);
    }
    Ok(full)
}

/// Normalize media type strings into `'photo' | 'video' | 'gif'`.
pub fn normalize_media_type(raw: &str, path_hint: Option<&str>) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "gif" | "animated_gif" => "gif",
        "video" | "mp4" | "webm" | "mov" => "video",
        "photo" | "image" | "jpg" | "jpeg" | "png" | "webp" => "photo",
        _ => infer_media_type_from_path(path_hint.unwrap_or_default()),
    }
}

fn infer_media_type_from_path(path: &str) -> &'static str {
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    match ext.as_str() {
        "gif" => "gif",
        "mp4" | "webm" | "mov" | "mkv" | "m4v" => "video",
        _ => "photo",
    }
}

fn is_supported_media_extension(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    matches!(
        ext.as_str(),
        "jpg" | "jpeg" | "png" | "webp" | "gif" | "mp4" | "webm" | "mov" | "mkv" | "m4v"
    )
}

fn inspect_disk_file(
    archive_root: &Path,
    local_rel_path: Option<&str>,
    fallback_size: Option<i64>,
) -> (&'static str, Option<i64>) {
    let Some(rel) = local_rel_path else {
        return (LOCAL_STATE_MISSING, fallback_size);
    };
    let Ok(full) = resolve_asset_path(archive_root, rel) else {
        return (LOCAL_STATE_MISSING, fallback_size);
    };
    match fs::metadata(&full) {
        Ok(meta) if meta.is_file() => {
            let len = meta.len() as i64;
            if len > 0 {
                (LOCAL_STATE_PRESENT, Some(len))
            } else {
                (LOCAL_STATE_CORRUPTED, Some(0))
            }
        }
        _ => (LOCAL_STATE_MISSING, fallback_size),
    }
}

fn join_tweet_rel_path(archive_dir: Option<&str>, media_rel: Option<&str>) -> Option<String> {
    let media_rel = media_rel
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .and_then(|value| normalize_rel_path_str(value).ok())?;
    let Some(dir) = archive_dir
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .and_then(|value| normalize_rel_path_str(value).ok())
    else {
        return Some(media_rel);
    };
    if media_rel == dir || media_rel.starts_with(&format!("{dir}/")) {
        Some(media_rel)
    } else {
        normalize_rel_path_str(&format!("{dir}/{media_rel}")).ok()
    }
}

fn collect_tweet_json_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if let Ok(meta) = fs::symlink_metadata(&path)
            && meta.file_type().is_symlink()
        {
            continue;
        }
        if path.is_dir() {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name.starts_with('.') || name == "_staging" || name == "backups" {
                continue;
            }
            collect_tweet_json_files(&path, out);
        } else if path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.eq_ignore_ascii_case("tweet.json"))
        {
            out.push(path);
        }
    }
}

/// Fast, non-blocking rebuild of `media_assets` from both existing SQLite
/// `media` rows and `<archive_root>` on-disk `tweet.json` archives.
///
/// - Never computes SHA-256 (leaves `sha256` as `NULL` on new rows and
///   preserves existing `sha256` when `file_size` is unchanged).
/// - Synchronizes `tweets.expected_media_count`.
/// - Idempotent when executed repeatedly on the same directory.
pub fn rebuild_media_assets(
    database: &Database,
    archive_root: &Path,
    now: &str,
) -> Result<AssetScanReport, StorageError> {
    let mut report = AssetScanReport::default();
    let mut tweet_media_counts: HashMap<String, i64> = HashMap::new();

    // Phase A: Reconcile existing DB `tweets` + `media` rows.
    let db_rows = database.list_all_legacy_media_for_scan()?;
    for row in db_rows {
        let normalized_rel = join_tweet_rel_path(
            row.archive_directory.as_deref(),
            row.relative_path.as_deref(),
        );
        let (local_state, file_size) =
            inspect_disk_file(archive_root, normalized_rel.as_deref(), row.size_bytes);
        let media_type = normalize_media_type(&row.media_type, normalized_rel.as_deref());

        database.upsert_media_asset(&UpsertMediaAsset {
            tweet_id: row.tweet_id.clone(),
            media_index: row.media_index,
            media_type: media_type.to_owned(),
            source_url: None,
            local_rel_path: normalized_rel,
            file_size,
            sha256: None, // Never hash during fast rebuild; existing sha256 preserved if size matches.
            width: None,
            height: None,
            duration_ms: None,
            local_state: local_state.to_owned(),
            now: now.to_owned(),
        })?;
        count_state(&mut report, local_state);
        *tweet_media_counts.entry(row.tweet_id).or_insert(0) += 1;
    }

    // Phase B: Scan `<archive_root>/Tweets` (or `<archive_root>`) for `tweet.json`
    // archives to capture any media on disk not yet in `media`.
    if archive_root.is_dir() {
        let scan_root = {
            let tweets_dir = archive_root.join("Tweets");
            if tweets_dir.is_dir() {
                tweets_dir
            } else {
                archive_root.to_path_buf()
            }
        };
        let mut json_files = Vec::new();
        collect_tweet_json_files(&scan_root, &mut json_files);
        json_files.sort();

        for json_path in json_files {
            let Some(tweet_dir) = json_path.parent() else {
                continue;
            };
            let Ok(rel_dir) = tweet_dir.strip_prefix(archive_root) else {
                continue;
            };
            let Ok(rel_dir_posix) = normalize_rel_path(rel_dir) else {
                continue;
            };
            let Ok(raw) = fs::read_to_string(&json_path) else {
                continue;
            };
            let Ok(metadata) = serde_json::from_str::<xarchive_core::ArchiveMetadata>(&raw) else {
                continue;
            };

            let mut count_for_tweet = 0i64;
            if !metadata.media.is_empty() {
                let mut entries = metadata.media.clone();
                entries.sort_by_key(|m| m.index);
                for entry in entries {
                    let media_index = entry.index as i64;
                    let rel_path = join_tweet_rel_path(Some(&rel_dir_posix), Some(&entry.file));
                    let (local_state, file_size) = inspect_disk_file(
                        archive_root,
                        rel_path.as_deref(),
                        Some(entry.size_bytes as i64),
                    );
                    let media_type = normalize_media_type(&entry.media_type, rel_path.as_deref());

                    database.upsert_media_asset(&UpsertMediaAsset {
                        tweet_id: metadata.tweet_id.clone(),
                        media_index,
                        media_type: media_type.to_owned(),
                        source_url: None,
                        local_rel_path: rel_path,
                        file_size,
                        sha256: None,
                        width: None,
                        height: None,
                        duration_ms: None,
                        local_state: local_state.to_owned(),
                        now: now.to_owned(),
                    })?;
                    count_state(&mut report, local_state);
                    count_for_tweet += 1;
                }
            } else if let Ok(dir_entries) = fs::read_dir(tweet_dir) {
                let mut loose_files: Vec<PathBuf> = dir_entries
                    .flatten()
                    .map(|e| e.path())
                    .filter(|p| p.is_file() && is_supported_media_extension(p))
                    .collect();
                loose_files.sort();
                for (idx, file_path) in loose_files.into_iter().enumerate() {
                    let Ok(rel) = file_path.strip_prefix(archive_root) else {
                        continue;
                    };
                    let Ok(rel_posix) = normalize_rel_path(rel) else {
                        continue;
                    };
                    let (local_state, file_size) =
                        inspect_disk_file(archive_root, Some(&rel_posix), None);
                    let media_type = infer_media_type_from_path(&rel_posix);
                    database.upsert_media_asset(&UpsertMediaAsset {
                        tweet_id: metadata.tweet_id.clone(),
                        media_index: (idx as i64) + 1,
                        media_type: media_type.to_owned(),
                        source_url: None,
                        local_rel_path: Some(rel_posix),
                        file_size,
                        sha256: None,
                        width: None,
                        height: None,
                        duration_ms: None,
                        local_state: local_state.to_owned(),
                        now: now.to_owned(),
                    })?;
                    count_state(&mut report, local_state);
                    count_for_tweet += 1;
                }
            }

            let entry = tweet_media_counts.entry(metadata.tweet_id).or_insert(0);
            if count_for_tweet > *entry {
                *entry = count_for_tweet;
            }
        }
    }

    report.tweets_scanned = tweet_media_counts.len();
    for (tweet_id, expected_count) in tweet_media_counts {
        database.set_tweet_expected_media_count(&tweet_id, expected_count)?;
    }

    Ok(report)
}

/// Re-validate every existing `media_assets` row against `archive_root`
/// (used after importing a `schema_version: 2` snapshot on another machine).
pub fn refresh_media_assets_local_state(
    database: &Database,
    archive_root: &Path,
    now: &str,
) -> Result<AssetScanReport, StorageError> {
    let assets = database.list_all_media_assets()?;
    let mut report = AssetScanReport::default();
    let mut seen_tweets = std::collections::HashSet::new();

    for asset in assets {
        let normalized_rel = asset
            .local_rel_path
            .as_deref()
            .and_then(|p| normalize_rel_path_str(p).ok());
        let (local_state, file_size) =
            inspect_disk_file(archive_root, normalized_rel.as_deref(), asset.file_size);
        database.upsert_media_asset(&UpsertMediaAsset {
            tweet_id: asset.tweet_id.clone(),
            media_index: asset.media_index,
            media_type: asset.media_type,
            source_url: asset.source_url,
            local_rel_path: normalized_rel,
            file_size,
            sha256: None,
            width: asset.width,
            height: asset.height,
            duration_ms: asset.duration_ms,
            local_state: local_state.to_owned(),
            now: now.to_owned(),
        })?;
        count_state(&mut report, local_state);
        seen_tweets.insert(asset.tweet_id);
    }

    report.tweets_scanned = seen_tweets.len();
    Ok(report)
}

/// Lazily compute and persist SHA-256 for a single `media_assets` row on
/// demand. Returns `Ok(Some(sha256))` if computed or already cached, or
/// `Ok(None)` if the file is missing/empty on disk.
pub fn compute_media_asset_sha256_lazy(
    database: &Database,
    archive_root: &Path,
    asset_id: i64,
    now: &str,
) -> Result<Option<String>, StorageError> {
    let Some(asset) = database.get_media_asset(asset_id)? else {
        return Ok(None);
    };
    if let Some(existing) = asset.sha256.filter(|s| !s.trim().is_empty()) {
        return Ok(Some(existing));
    }
    let Some(rel_path) = asset.local_rel_path.as_deref() else {
        return Ok(None);
    };
    let full_path = resolve_asset_path(archive_root, rel_path)?;
    let Ok(meta) = fs::metadata(&full_path) else {
        return Ok(None);
    };
    if !meta.is_file() || meta.len() == 0 {
        return Ok(None);
    }
    let digest = FileStore::sha256(&full_path)?;
    database.update_media_asset_sha256(asset_id, &digest, now)?;
    Ok(Some(digest))
}

fn count_state(report: &mut AssetScanReport, state: &str) {
    report.assets_upserted += 1;
    match state {
        LOCAL_STATE_PRESENT => report.present_count += 1,
        LOCAL_STATE_CORRUPTED => report.corrupted_count += 1,
        _ => report.missing_count += 1,
    }
}
