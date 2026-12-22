//! Post-commit cross-tweet media content deduplication (SHA-256 hard links)
//! and on-demand batch backfill.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::*;
use crate::DedupOutcome;

/// Summary of a post-commit deduplication pass for a single archived tweet.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaDedupReport {
    pub hard_linked: u64,
    pub fallback_copies: u64,
    pub skipped: u64,
    pub saved_bytes: u64,
}

/// Summary of an on-demand [`ArchiveService::backfill_media_dedup_batch`] pass.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaDedupBackfillReport {
    pub hashed_files: u64,
    pub hard_linked: u64,
    pub fallback_copies: u64,
    pub skipped: u64,
    pub saved_bytes: u64,
}

struct DedupCandidateRow {
    media_id: i64,
    archive_directory: String,
    relative_path: String,
    size_bytes: u64,
    sha256: String,
}

struct DedupSourceRow {
    media_id: i64,
    archive_directory: String,
    relative_path: String,
    content_link_group: Option<String>,
}

/// Resolve a stored `media.relative_path` to a validated path relative to
/// `archive_root`, refusing traversal, absolute paths, symlinks, and Windows
/// reparse points via [`FileStore::resolve_archive_file_within`].
fn resolve_archive_relative_path(
    files: &FileStore,
    archive_directory: &str,
    relative_path: &str,
) -> Option<(PathBuf, PathBuf)> {
    let trimmed = relative_path.trim();
    if trimmed.is_empty() {
        return None;
    }
    let rel = PathBuf::from(trimmed);
    if let Ok(canonical) = files.resolve_archive_file_within(&rel) {
        return Some((rel, canonical));
    }
    let joined = Path::new(archive_directory.trim()).join(trimmed);
    let canonical = files.resolve_archive_file_within(&joined).ok()?;
    Some((joined, canonical))
}

impl ArchiveService {
    /// Post-commit best-effort deduplication for one archived tweet's media.
    ///
    /// Reuses the `sha256` and `size_bytes` already computed by `metadata.rs`
    /// and persisted in SQLite. Only unpurged archive entries
    /// (`tweets.local_media_purged_at IS NULL`) are eligible as link sources.
    /// Hard-link failures degrade silently to keeping independent copies.
    pub fn deduplicate_tweet_media_post_commit(
        &mut self,
        tweet_row_id: i64,
        now: &str,
    ) -> Result<MediaDedupReport, StorageError> {
        let rows = self.load_tweet_dedup_candidates(tweet_row_id)?;
        let mut report = MediaDedupReport::default();
        for target in rows {
            match self.deduplicate_single_media_row(&target, false, Some(now)) {
                Ok(SingleDedupOutcome::HardLinked(bytes)) => {
                    report.hard_linked += 1;
                    report.saved_bytes = report.saved_bytes.saturating_add(bytes);
                }
                Ok(SingleDedupOutcome::FallbackCopy) => report.fallback_copies += 1,
                Ok(SingleDedupOutcome::NoMatch) => {}
                Ok(SingleDedupOutcome::Skipped) | Err(_) => report.skipped += 1,
            }
        }
        Ok(report)
    }

    /// On-demand, non-blocking batch backfill for historical archives.
    ///
    /// **Not called automatically at startup.** Scans up to `limit` unpurged
    /// media rows missing `sha256`, verifies containment via
    /// [`FileStore::resolve_archive_file_within`], computes SHA-256, and writes
    /// it back. When `deduplicate_existing` is `true`, also attempts safe
    /// hard-link deduplication for up to `limit` unpurged media rows that
    /// already have `sha256` but no `content_link_group`.
    pub fn backfill_media_dedup_batch(
        &mut self,
        limit: usize,
        deduplicate_existing: bool,
    ) -> Result<MediaDedupBackfillReport, StorageError> {
        let mut report = MediaDedupBackfillReport::default();
        if limit == 0 {
            return Ok(report);
        }
        let limit_i64 = i64::try_from(limit).unwrap_or(i64::MAX);

        let missing_hash_rows = {
            let mut stmt = self.database.connection.prepare(
                "SELECT m.id, t.archive_directory, m.relative_path
                 FROM media m
                 JOIN tweets t ON t.id = m.tweet_id
                 WHERE (m.sha256 IS NULL OR m.sha256 = '')
                   AND m.relative_path IS NOT NULL AND m.relative_path != ''
                   AND t.archived_at IS NOT NULL
                   AND t.archive_directory IS NOT NULL
                   AND t.local_media_purged_at IS NULL
                 ORDER BY m.id ASC
                 LIMIT ?1",
            )?;
            stmt.query_map([limit_i64], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?
        };

        for (media_id, archive_directory, relative_path) in missing_hash_rows {
            let Some((_rel, canonical)) =
                resolve_archive_relative_path(&self.files, &archive_directory, &relative_path)
            else {
                report.skipped += 1;
                continue;
            };
            let Ok(meta) = fs::symlink_metadata(&canonical) else {
                report.skipped += 1;
                continue;
            };
            if !meta.file_type().is_file() || crate::file_store::is_reparse_point(&meta) {
                report.skipped += 1;
                continue;
            }
            let Ok(sha256) = FileStore::sha256(&canonical) else {
                report.skipped += 1;
                continue;
            };
            let size_i64 = i64::try_from(meta.len()).unwrap_or(i64::MAX);
            self.database.connection.execute(
                "UPDATE media
                 SET sha256 = ?1,
                     size_bytes = CASE WHEN size_bytes IS NULL OR size_bytes = 0 THEN ?2 ELSE size_bytes END,
                     updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                 WHERE id = ?3",
                rusqlite::params![sha256, size_i64, media_id],
            )?;
            report.hashed_files += 1;
        }

        if deduplicate_existing {
            let candidates = {
                let mut stmt = self.database.connection.prepare(
                    "SELECT m.id, t.archive_directory, m.relative_path, m.size_bytes, m.sha256
                     FROM media m
                     JOIN tweets t ON t.id = m.tweet_id
                     WHERE m.sha256 IS NOT NULL AND m.sha256 != ''
                       AND m.content_link_group IS NULL
                       AND m.size_bytes IS NOT NULL AND m.size_bytes > 0
                       AND m.relative_path IS NOT NULL AND m.relative_path != ''
                       AND t.archived_at IS NOT NULL
                       AND t.archive_directory IS NOT NULL
                       AND t.local_media_purged_at IS NULL
                     ORDER BY m.id ASC
                     LIMIT ?1",
                )?;
                stmt.query_map([limit_i64], |row| {
                    Ok(DedupCandidateRow {
                        media_id: row.get(0)?,
                        archive_directory: row.get(1)?,
                        relative_path: row.get(2)?,
                        size_bytes: row.get::<_, i64>(3)?.max(0) as u64,
                        sha256: row.get(4)?,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?
            };
            for target in candidates {
                match self.deduplicate_single_media_row(&target, true, None) {
                    Ok(SingleDedupOutcome::HardLinked(bytes)) => {
                        report.hard_linked += 1;
                        report.saved_bytes = report.saved_bytes.saturating_add(bytes);
                    }
                    Ok(SingleDedupOutcome::FallbackCopy) => report.fallback_copies += 1,
                    Ok(SingleDedupOutcome::NoMatch) => {}
                    Ok(SingleDedupOutcome::Skipped) | Err(_) => report.skipped += 1,
                }
            }
        }

        Ok(report)
    }

    fn load_tweet_dedup_candidates(
        &self,
        tweet_row_id: i64,
    ) -> Result<Vec<DedupCandidateRow>, StorageError> {
        let mut stmt = self.database.connection.prepare(
            "SELECT m.id, t.archive_directory, m.relative_path, m.size_bytes, m.sha256
             FROM media m
             JOIN tweets t ON t.id = m.tweet_id
             WHERE m.tweet_id = ?1
               AND m.sha256 IS NOT NULL AND m.sha256 != ''
               AND m.content_link_group IS NULL
               AND m.size_bytes IS NOT NULL AND m.size_bytes > 0
               AND m.relative_path IS NOT NULL AND m.relative_path != ''
               AND t.archived_at IS NOT NULL
               AND t.archive_directory IS NOT NULL
               AND t.local_media_purged_at IS NULL
             ORDER BY m.media_index ASC",
        )?;
        let rows = stmt
            .query_map([tweet_row_id], |row| {
                Ok(DedupCandidateRow {
                    media_id: row.get(0)?,
                    archive_directory: row.get(1)?,
                    relative_path: row.get(2)?,
                    size_bytes: row.get::<_, i64>(3)?.max(0) as u64,
                    sha256: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    fn find_dedup_source(
        &self,
        target: &DedupCandidateRow,
        prefer_earlier_id: bool,
    ) -> Result<Option<DedupSourceRow>, StorageError> {
        let sql = if prefer_earlier_id {
            "SELECT m.id, t.archive_directory, m.relative_path, m.content_link_group
             FROM media m
             JOIN tweets t ON t.id = m.tweet_id
             WHERE m.sha256 = ?1
               AND m.id != ?2
               AND m.size_bytes = ?3
               AND (m.content_link_group IS NOT NULL OR m.id < ?2)
               AND m.relative_path IS NOT NULL AND m.relative_path != ''
               AND t.archived_at IS NOT NULL
               AND t.archive_directory IS NOT NULL
               AND t.local_media_purged_at IS NULL
             ORDER BY (m.content_link_group IS NOT NULL) DESC, m.id ASC
             LIMIT 1"
        } else {
            "SELECT m.id, t.archive_directory, m.relative_path, m.content_link_group
             FROM media m
             JOIN tweets t ON t.id = m.tweet_id
             WHERE m.sha256 = ?1
               AND m.id != ?2
               AND m.size_bytes = ?3
               AND m.relative_path IS NOT NULL AND m.relative_path != ''
               AND t.archived_at IS NOT NULL
               AND t.archive_directory IS NOT NULL
               AND t.local_media_purged_at IS NULL
             ORDER BY (m.content_link_group IS NOT NULL) DESC, m.id ASC
             LIMIT 1"
        };
        let size_i64 = i64::try_from(target.size_bytes).unwrap_or(i64::MAX);
        let mut stmt = self.database.connection.prepare(sql)?;
        let mut rows = stmt.query(rusqlite::params![target.sha256, target.media_id, size_i64])?;
        if let Some(row) = rows.next()? {
            Ok(Some(DedupSourceRow {
                media_id: row.get(0)?,
                archive_directory: row.get(1)?,
                relative_path: row.get(2)?,
                content_link_group: row.get(3)?,
            }))
        } else {
            Ok(None)
        }
    }

    fn deduplicate_single_media_row(
        &mut self,
        target: &DedupCandidateRow,
        prefer_earlier_id: bool,
        now: Option<&str>,
    ) -> Result<SingleDedupOutcome, StorageError> {
        let Some(source) = self.find_dedup_source(target, prefer_earlier_id)? else {
            return Ok(SingleDedupOutcome::NoMatch);
        };
        let Some((source_rel, _)) = resolve_archive_relative_path(
            &self.files,
            &source.archive_directory,
            &source.relative_path,
        ) else {
            return Ok(SingleDedupOutcome::Skipped);
        };
        let Some((target_rel, _)) = resolve_archive_relative_path(
            &self.files,
            &target.archive_directory,
            &target.relative_path,
        ) else {
            return Ok(SingleDedupOutcome::Skipped);
        };
        if source_rel == target_rel {
            return Ok(SingleDedupOutcome::Skipped);
        }
        match self.files.deduplicate_file_with_hard_link(
            &source_rel,
            &target_rel,
            target.size_bytes,
            &target.sha256,
        )? {
            DedupOutcome::HardLinked => {
                let group_id = source
                    .content_link_group
                    .unwrap_or_else(|| format!("hl:{}", target.sha256));
                let tx = self.database.connection.unchecked_transaction()?;
                if let Some(ts) = now {
                    tx.execute(
                        "UPDATE media
                         SET content_link_group = ?1, updated_at = ?2
                         WHERE id = ?3 AND content_link_group IS NULL",
                        rusqlite::params![group_id, ts, source.media_id],
                    )?;
                    tx.execute(
                        "UPDATE media
                         SET content_link_group = ?1, duplicate_of_media_id = ?2, updated_at = ?3
                         WHERE id = ?4",
                        rusqlite::params![group_id, source.media_id, ts, target.media_id],
                    )?;
                } else {
                    tx.execute(
                        "UPDATE media
                         SET content_link_group = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                         WHERE id = ?2 AND content_link_group IS NULL",
                        rusqlite::params![group_id, source.media_id],
                    )?;
                    tx.execute(
                        "UPDATE media
                         SET content_link_group = ?1, duplicate_of_media_id = ?2, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                         WHERE id = ?3",
                        rusqlite::params![group_id, source.media_id, target.media_id],
                    )?;
                }
                tx.commit()?;
                Ok(SingleDedupOutcome::HardLinked(target.size_bytes))
            }
            DedupOutcome::FallbackCopy => Ok(SingleDedupOutcome::FallbackCopy),
        }
    }
}

enum SingleDedupOutcome {
    NoMatch,
    Skipped,
    FallbackCopy,
    HardLinked(u64),
}
