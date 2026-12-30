use rusqlite::{OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};

use crate::{Database, StorageError};

pub const WATCH_RUNS_RETENTION_LIMIT: usize = 20;
pub const MIN_WATCH_TARGET_INTERVAL_MINUTES: u32 = 15;
pub const MAX_WATCH_TARGET_INTERVAL_MINUTES: u32 = 10_080;
pub const WATCH_SOURCE_ACCOUNT: &str = "account";
pub const WATCH_SOURCE_BOOKMARKS: &str = "bookmarks";
pub const WATCH_BOOKMARKS_ID: &str = "watch-bookmarks";
pub const WATCH_BOOKMARKS_URL: &str = "https://x.com/i/bookmarks";
pub const WATCH_BACKFILL_IDLE: &str = "idle";
pub const WATCH_BACKFILL_ACTIVE: &str = "active";
pub const WATCH_BACKFILL_COMPLETED: &str = "completed";
pub const MAX_RECENT_ARCHIVED_TWEET_IDS: usize = 2_000;
pub const DEFAULT_TRANSIENT_FAILURE_COOLDOWN_MINUTES: i64 = 60;
pub const DEFAULT_TRANSIENT_FAILURE_STORM_THRESHOLD: i64 = 3;
pub const PERMANENT_WATCH_FAILURE_CODES: &[&str] = &[
    "TWEET_NOT_FOUND",
    "TWEET_DELETED",
    "ACCOUNT_SUSPENDED",
    "TWEET_UNAVAILABLE",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
pub struct WatchTargetRecord {
    pub id: String,
    pub source_type: String,
    pub source_key: String,
    pub username: String,
    pub profile_url: String,
    pub enabled: bool,
    pub interval_minutes: u32,
    pub include_reposts: bool,
    pub include_without_media: bool,
    pub media_kind: Option<String>,
    pub tags: Vec<String>,
    pub browser: Option<String>,
    pub profile: Option<String>,
    pub last_seen_tweet_id: Option<String>,
    pub last_checked_at: Option<String>,
    pub next_run_at: Option<String>,
    pub consecutive_failures: u32,
    pub paused_reason: Option<String>,
    pub last_error_code: Option<String>,
    pub last_error_message: Option<String>,
    #[ts(type = "number")]
    pub last_new_count: u64,
    pub last_batch_id: Option<String>,
    pub backfill_mode: String,
    pub last_stop_reason: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpsertWatchTarget {
    pub id: Option<String>,
    pub source_type: Option<String>,
    pub source_key: Option<String>,
    pub username: String,
    pub profile_url: String,
    pub enabled: bool,
    pub interval_minutes: u32,
    pub include_reposts: bool,
    pub include_without_media: bool,
    pub media_kind: Option<String>,
    pub tags: Vec<String>,
    pub browser: Option<String>,
    pub profile: Option<String>,
    pub next_run_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
pub struct WatchRunRecord {
    #[ts(type = "number")]
    pub id: i64,
    pub target_id: String,
    pub batch_id: Option<String>,
    pub trigger_kind: String,
    pub status: String,
    #[ts(type = "number")]
    pub discovered_count: u64,
    #[ts(type = "number")]
    pub new_enqueued_count: u64,
    #[ts(type = "number")]
    pub created_count: u64,
    #[ts(type = "number")]
    pub reused_count: u64,
    #[ts(type = "number")]
    pub skipped_count: u64,
    pub stop_reason: Option<String>,
    #[ts(type = "number | null")]
    pub raw_records: Option<u64>,
    #[ts(type = "number | null")]
    pub parsed_records: Option<u64>,
    #[ts(type = "number | null")]
    pub rejected_records: Option<u64>,
    #[ts(type = "number | null")]
    pub filtered_records: Option<u64>,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub started_at: String,
    pub finished_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewWatchRun {
    pub target_id: String,
    pub batch_id: Option<String>,
    pub trigger_kind: String,
    pub status: String,
    pub discovered_count: u64,
    pub new_enqueued_count: u64,
    pub created_count: u64,
    pub reused_count: u64,
    pub skipped_count: u64,
    pub stop_reason: Option<String>,
    pub raw_records: Option<u64>,
    pub parsed_records: Option<u64>,
    pub rejected_records: Option<u64>,
    pub filtered_records: Option<u64>,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub started_at: String,
    pub finished_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchTargetRunUpdate {
    Succeeded {
        last_checked_at: String,
        latest_tweet_id: Option<String>,
        next_run_at: String,
        new_enqueued_count: u64,
        batch_id: Option<String>,
        stop_reason: Option<String>,
        backfill_mode: Option<String>,
        updated_at: String,
    },
    Deferred {
        next_run_at: String,
        updated_at: String,
    },
    Failed {
        consecutive_failures: u32,
        paused_reason: Option<String>,
        disable_target: bool,
        next_run_at: Option<String>,
        error_code: Option<String>,
        error_message: Option<String>,
        batch_id: Option<String>,
        stop_reason: Option<String>,
        updated_at: String,
    },
}

/// Normalize an X/Twitter handle by trimming whitespace, stripping leading `@`
/// symbols, and lowercasing.
pub fn normalize_watch_username(raw: &str) -> Result<String, StorageError> {
    let normalized = raw
        .trim()
        .trim_start_matches('@')
        .trim()
        .to_ascii_lowercase();
    if normalized.is_empty()
        || normalized.len() > 64
        || normalized
            .chars()
            .any(|ch| ch.is_control() || ch.is_whitespace())
    {
        return Err(StorageError::InvalidMetadata(
            "watch target username is invalid".into(),
        ));
    }
    Ok(normalized)
}

/// Choose the newer tweet ID by comparing Twitter Snowflake IDs numerically as
/// `u64`, falling back to lexicographical string order when either value is not
/// a base-10 `u64`.
pub fn pick_newer_tweet_id(current: Option<&str>, candidate: Option<&str>) -> Option<String> {
    let current = current.map(str::trim).filter(|s| !s.is_empty());
    let candidate = candidate.map(str::trim).filter(|s| !s.is_empty());
    match (current, candidate) {
        (None, None) => None,
        (Some(cur), None) => Some(cur.to_owned()),
        (None, Some(cand)) => Some(cand.to_owned()),
        (Some(cur), Some(cand)) => {
            let candidate_is_newer = match (cur.parse::<u64>(), cand.parse::<u64>()) {
                (Ok(cur_id), Ok(cand_id)) => cand_id > cur_id,
                _ => cand > cur,
            };
            Some(if candidate_is_newer { cand } else { cur }.to_owned())
        }
    }
}

fn sanitize_tags(tags: &[String]) -> Vec<String> {
    let mut cleaned = Vec::new();
    for tag in tags {
        let trimmed = tag.trim();
        if trimmed.is_empty() || trimmed.len() > 128 || trimmed.chars().any(char::is_control) {
            continue;
        }
        if !cleaned.iter().any(|existing: &String| existing == trimmed) {
            cleaned.push(trimmed.to_owned());
        }
    }
    cleaned
}

fn sanitize_optional_text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

/// Normalize `(source_type, source_key, username, profile_url, default_id)`.
pub fn normalize_watch_source(
    source_type: Option<&str>,
    source_key: Option<&str>,
    username: &str,
    profile_url: &str,
) -> Result<(String, String, String, String, String), StorageError> {
    let kind = source_type
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(WATCH_SOURCE_ACCOUNT)
        .to_ascii_lowercase();
    match kind.as_str() {
        WATCH_SOURCE_BOOKMARKS => Ok((
            WATCH_SOURCE_BOOKMARKS.to_owned(),
            WATCH_SOURCE_BOOKMARKS.to_owned(),
            WATCH_SOURCE_BOOKMARKS.to_owned(),
            WATCH_BOOKMARKS_URL.to_owned(),
            WATCH_BOOKMARKS_ID.to_owned(),
        )),
        WATCH_SOURCE_ACCOUNT => {
            let raw_handle = source_key
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(username);
            let normalized = normalize_watch_username(raw_handle)?;
            let url = profile_url.trim();
            if url.is_empty() {
                return Err(StorageError::InvalidMetadata(
                    "watch target profile_url is required".into(),
                ));
            }
            Ok((
                WATCH_SOURCE_ACCOUNT.to_owned(),
                normalized.clone(),
                normalized.clone(),
                url.to_owned(),
                format!("watch-{normalized}"),
            ))
        }
        other => Err(StorageError::InvalidMetadata(format!(
            "unsupported watch source_type: {other}"
        ))),
    }
}

fn map_watch_target(row: &Row<'_>) -> rusqlite::Result<WatchTargetRecord> {
    let tags_json: String = row.get(10)?;
    let tags = serde_json::from_str::<Vec<String>>(&tags_json).unwrap_or_default();
    Ok(WatchTargetRecord {
        id: row.get(0)?,
        source_type: row.get(1)?,
        source_key: row.get(2)?,
        username: row.get(3)?,
        profile_url: row.get(4)?,
        enabled: row.get::<_, i64>(5)? != 0,
        interval_minutes: row.get::<_, i64>(6)?.max(1) as u32,
        include_reposts: row.get::<_, i64>(7)? != 0,
        include_without_media: row.get::<_, i64>(8)? != 0,
        media_kind: row.get(9)?,
        tags,
        browser: row.get(11)?,
        profile: row.get(12)?,
        last_seen_tweet_id: row.get(13)?,
        last_checked_at: row.get(14)?,
        next_run_at: row.get(15)?,
        consecutive_failures: row.get::<_, i64>(16)?.max(0) as u32,
        paused_reason: row.get(17)?,
        last_error_code: row.get(18)?,
        last_error_message: row.get(19)?,
        last_new_count: row.get::<_, i64>(20)?.max(0) as u64,
        last_batch_id: row.get(21)?,
        backfill_mode: row.get(22)?,
        last_stop_reason: row.get(23)?,
        created_at: row.get(24)?,
        updated_at: row.get(25)?,
    })
}

fn opt_u64(value: Option<i64>) -> Option<u64> {
    value.map(|v| v.max(0) as u64)
}

fn map_watch_run(row: &Row<'_>) -> rusqlite::Result<WatchRunRecord> {
    Ok(WatchRunRecord {
        id: row.get(0)?,
        target_id: row.get(1)?,
        batch_id: row.get(2)?,
        trigger_kind: row.get(3)?,
        status: row.get(4)?,
        discovered_count: row.get::<_, i64>(5)?.max(0) as u64,
        new_enqueued_count: row.get::<_, i64>(6)?.max(0) as u64,
        created_count: row.get::<_, i64>(7)?.max(0) as u64,
        reused_count: row.get::<_, i64>(8)?.max(0) as u64,
        skipped_count: row.get::<_, i64>(9)?.max(0) as u64,
        stop_reason: row.get(10)?,
        raw_records: opt_u64(row.get(11)?),
        parsed_records: opt_u64(row.get(12)?),
        rejected_records: opt_u64(row.get(13)?),
        filtered_records: opt_u64(row.get(14)?),
        error_code: row.get(15)?,
        error_message: row.get(16)?,
        started_at: row.get(17)?,
        finished_at: row.get(18)?,
    })
}

const WATCH_TARGET_COLUMNS: &str = "\
    id, source_type, source_key, username, profile_url, enabled, interval_minutes, \
    include_reposts, include_without_media, media_kind, tags_json, \
    browser, profile, last_seen_tweet_id, last_checked_at, next_run_at, \
    consecutive_failures, paused_reason, last_error_code, last_error_message, \
    last_new_count, last_batch_id, backfill_mode, last_stop_reason, created_at, updated_at";

const WATCH_RUN_COLUMNS: &str = "\
    id, target_id, batch_id, trigger_kind, status, \
    discovered_count, new_enqueued_count, created_count, reused_count, skipped_count, \
    stop_reason, raw_records, parsed_records, rejected_records, filtered_records, \
    error_code, error_message, started_at, finished_at";

impl Database {
    pub fn list_watch_targets(&self) -> Result<Vec<WatchTargetRecord>, StorageError> {
        let sql = format!(
            "SELECT {WATCH_TARGET_COLUMNS} FROM watch_targets ORDER BY enabled DESC, created_at DESC, username ASC"
        );
        let mut statement = self.connection.prepare(&sql)?;
        let rows = statement
            .query_map([], map_watch_target)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn get_watch_target(&self, id: &str) -> Result<Option<WatchTargetRecord>, StorageError> {
        let sql = format!("SELECT {WATCH_TARGET_COLUMNS} FROM watch_targets WHERE id = ?1");
        self.connection
            .query_row(&sql, params![id], map_watch_target)
            .optional()
            .map_err(StorageError::from)
    }

    pub fn get_watch_target_by_source(
        &self,
        source_type: &str,
        source_key: &str,
    ) -> Result<Option<WatchTargetRecord>, StorageError> {
        let sql = format!(
            "SELECT {WATCH_TARGET_COLUMNS} FROM watch_targets WHERE source_type = ?1 AND source_key = ?2"
        );
        self.connection
            .query_row(&sql, params![source_type, source_key], map_watch_target)
            .optional()
            .map_err(StorageError::from)
    }

    pub fn get_watch_target_by_username(
        &self,
        username: &str,
    ) -> Result<Option<WatchTargetRecord>, StorageError> {
        let normalized = normalize_watch_username(username)?;
        self.get_watch_target_by_source(WATCH_SOURCE_ACCOUNT, &normalized)
    }

    /// Return up to `limit` (capped at 2,000) most recently archived numeric
    /// tweet IDs.
    pub fn list_recent_archived_tweet_ids(
        &self,
        limit: usize,
    ) -> Result<Vec<String>, StorageError> {
        let capped = limit.clamp(1, MAX_RECENT_ARCHIVED_TWEET_IDS) as i64;
        let mut statement = self.connection.prepare(
            "SELECT tweet_id FROM tweets \
             WHERE archived_at IS NOT NULL \
             ORDER BY archived_at DESC, id DESC \
             LIMIT ?1",
        )?;
        let rows = statement
            .query_map(params![capped], |row| row.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows
            .into_iter()
            .filter(|id| !id.is_empty() && id.len() <= 32 && id.bytes().all(|b| b.is_ascii_digit()))
            .collect())
    }

    /// Return up to `limit` (capped at 2,000) deduplicated numeric tweet IDs
    /// that represent a safe bookmarks-watch discovery skip/boundary set:
    /// tweets that are already archived (`tweets.archived_at IS NOT NULL`),
    /// have a persisted active/complete `archive` job, or have a permanent
    /// failure error code (e.g. `TWEET_NOT_FOUND`).
    ///
    /// Retryable / non-active job states (`FAILED` with transient codes,
    /// `CANCELLED`, `INTERRUPTED`, `AUTH_REQUIRED`), non-archive jobs,
    /// metadata-only unarchived tweets, and unsubmitted batch candidates are
    /// excluded so they can be rediscovered and recovered.
    pub fn list_recent_known_watch_tweet_ids(
        &self,
        limit: usize,
    ) -> Result<Vec<String>, StorageError> {
        self.list_recent_known_watch_tweet_ids_for_watch(limit, None)
    }

    /// Extended watch known-ID query supporting optional transient-failure
    /// storm cooldown: when `transient_cooldown_since_iso` is `Some(cutoff)`,
    /// tweets with `>= DEFAULT_TRANSIENT_FAILURE_STORM_THRESHOLD` recent
    /// `FAILED` archive jobs since `cutoff` are temporarily suppressed to avoid
    /// retry storms, while passing `None` (e.g. backfill mode) lets retryable
    /// failures be rediscovered immediately.
    pub fn list_recent_known_watch_tweet_ids_for_watch(
        &self,
        limit: usize,
        transient_cooldown_since_iso: Option<&str>,
    ) -> Result<Vec<String>, StorageError> {
        let capped = limit.clamp(1, MAX_RECENT_ARCHIVED_TWEET_IDS) as i64;
        let cooldown_cutoff = transient_cooldown_since_iso.unwrap_or("9999-12-31T23:59:59Z");
        let storm_threshold = if transient_cooldown_since_iso.is_some() {
            DEFAULT_TRANSIENT_FAILURE_STORM_THRESHOLD
        } else {
            i64::MAX
        };
        let mut statement = self.connection.prepare(
            "SELECT tweet_id \
             FROM ( \
                 SELECT tweet_id, \
                        archived_at AS recency_ts, \
                        id AS recency_id \
                 FROM tweets \
                 WHERE archived_at IS NOT NULL \
                 UNION ALL \
                 SELECT t.tweet_id AS tweet_id, \
                        COALESCE(j.updated_at, j.created_at) AS recency_ts, \
                        j.rowid AS recency_id \
                 FROM jobs j \
                 JOIN tweets t ON t.id = j.tweet_id \
                 WHERE j.job_type = 'archive' \
                   AND ( \
                       j.state IN ( \
                           'QUEUED', \
                           'VALIDATING', \
                           'METADATA_READY', \
                           'TG_METADATA_SENDING', \
                           'TG_METADATA_SENT', \
                           'DOWNLOADING', \
                           'DOWNLOADED', \
                           'TG_MEDIA_UPLOADING', \
                           'COMPLETE' \
                       ) \
                       OR ( \
                           j.state = 'FAILED' \
                           AND j.last_error_code IN ( \
                               'TWEET_NOT_FOUND', \
                               'TWEET_DELETED', \
                               'ACCOUNT_SUSPENDED', \
                               'TWEET_UNAVAILABLE' \
                           ) \
                       ) \
                   ) \
                 UNION ALL \
                 SELECT t.tweet_id AS tweet_id, \
                        MAX(COALESCE(j.updated_at, j.created_at)) AS recency_ts, \
                        MAX(j.rowid) AS recency_id \
                 FROM jobs j \
                 JOIN tweets t ON t.id = j.tweet_id \
                 WHERE j.job_type = 'archive' \
                   AND j.state = 'FAILED' \
                   AND COALESCE(j.updated_at, j.created_at) >= ?2 \
                 GROUP BY t.tweet_id \
                 HAVING COUNT(*) >= ?3 \
             ) \
             GROUP BY tweet_id \
             ORDER BY MAX(recency_ts) DESC, MAX(recency_id) DESC \
             LIMIT ?1",
        )?;
        let rows = statement
            .query_map(params![capped, cooldown_cutoff, storm_threshold], |row| {
                row.get::<_, String>(0)
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows
            .into_iter()
            .filter(|id| !id.is_empty() && id.len() <= 32 && id.bytes().all(|b| b.is_ascii_digit()))
            .collect())
    }

    pub fn list_due_watch_targets(
        &self,
        now_iso: &str,
        limit: u32,
    ) -> Result<Vec<WatchTargetRecord>, StorageError> {
        let sql = format!(
            "SELECT {WATCH_TARGET_COLUMNS} FROM watch_targets \
             WHERE enabled = 1 AND (next_run_at IS NULL OR next_run_at <= ?1) \
             ORDER BY COALESCE(next_run_at, '') ASC, created_at ASC \
             LIMIT ?2"
        );
        let mut statement = self.connection.prepare(&sql)?;
        let rows = statement
            .query_map(params![now_iso, i64::from(limit.max(1))], map_watch_target)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn upsert_watch_target(
        &self,
        input: &UpsertWatchTarget,
        now_iso: &str,
    ) -> Result<WatchTargetRecord, StorageError> {
        let (source_type, source_key, username, profile_url, default_id) = normalize_watch_source(
            input.source_type.as_deref(),
            input.source_key.as_deref(),
            &input.username,
            &input.profile_url,
        )?;
        if !(MIN_WATCH_TARGET_INTERVAL_MINUTES..=MAX_WATCH_TARGET_INTERVAL_MINUTES)
            .contains(&input.interval_minutes)
        {
            return Err(StorageError::InvalidMetadata(format!(
                "watch target interval_minutes must be between {MIN_WATCH_TARGET_INTERVAL_MINUTES} and {MAX_WATCH_TARGET_INTERVAL_MINUTES}"
            )));
        }
        let tags_json = serde_json::to_string(&sanitize_tags(&input.tags))?;
        let media_kind = sanitize_optional_text(input.media_kind.as_deref());
        let browser = sanitize_optional_text(input.browser.as_deref());
        let profile = sanitize_optional_text(input.profile.as_deref());

        let existing = match input.id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Some(id) => match self.get_watch_target(id)? {
                Some(record) => Some(record),
                None => self.get_watch_target_by_source(&source_type, &source_key)?,
            },
            None => self.get_watch_target_by_source(&source_type, &source_key)?,
        };

        if let Some(existing) = existing {
            let re_enabling =
                input.enabled && (!existing.enabled || existing.paused_reason.is_some());
            let next_consecutive_failures = if re_enabling {
                0
            } else {
                existing.consecutive_failures
            };
            let next_paused_reason = if re_enabling {
                None
            } else {
                existing.paused_reason.clone()
            };
            let next_run_at = input
                .next_run_at
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .or(existing.next_run_at.clone());
            self.connection.execute(
                "UPDATE watch_targets SET \
                    source_type = ?2, \
                    source_key = ?3, \
                    username = ?4, \
                    profile_url = ?5, \
                    enabled = ?6, \
                    interval_minutes = ?7, \
                    include_reposts = ?8, \
                    include_without_media = ?9, \
                    media_kind = ?10, \
                    tags_json = ?11, \
                    browser = ?12, \
                    profile = ?13, \
                    next_run_at = ?14, \
                    consecutive_failures = ?15, \
                    paused_reason = ?16, \
                    updated_at = ?17 \
                 WHERE id = ?1",
                params![
                    existing.id,
                    source_type,
                    source_key,
                    username,
                    profile_url,
                    i64::from(input.enabled),
                    i64::from(input.interval_minutes),
                    i64::from(input.include_reposts),
                    i64::from(input.include_without_media),
                    media_kind,
                    tags_json,
                    browser,
                    profile,
                    next_run_at,
                    i64::from(next_consecutive_failures),
                    next_paused_reason,
                    now_iso,
                ],
            )?;
            return self
                .get_watch_target(&existing.id)?
                .ok_or_else(|| StorageError::InvalidState("updated watch target missing".into()));
        }

        let id = input
            .id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .unwrap_or(default_id);
        let next_run_at = sanitize_optional_text(input.next_run_at.as_deref());
        self.connection.execute(
            "INSERT INTO watch_targets ( \
                id, source_type, source_key, username, profile_url, enabled, interval_minutes, \
                include_reposts, include_without_media, media_kind, tags_json, \
                browser, profile, next_run_at, created_at, updated_at \
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?15)",
            params![
                id,
                source_type,
                source_key,
                username,
                profile_url,
                i64::from(input.enabled),
                i64::from(input.interval_minutes),
                i64::from(input.include_reposts),
                i64::from(input.include_without_media),
                media_kind,
                tags_json,
                browser,
                profile,
                next_run_at,
                now_iso,
            ],
        )?;
        self.get_watch_target(&id)?
            .ok_or_else(|| StorageError::InvalidState("inserted watch target missing".into()))
    }

    pub fn toggle_watch_target(
        &self,
        id: &str,
        enabled: bool,
        next_run_at: Option<&str>,
        now_iso: &str,
    ) -> Result<Option<WatchTargetRecord>, StorageError> {
        let Some(existing) = self.get_watch_target(id)? else {
            return Ok(None);
        };
        if enabled {
            let effective_next_run = sanitize_optional_text(next_run_at).or(existing.next_run_at);
            self.connection.execute(
                "UPDATE watch_targets SET \
                    enabled = 1, \
                    paused_reason = NULL, \
                    consecutive_failures = 0, \
                    next_run_at = ?2, \
                    updated_at = ?3 \
                 WHERE id = ?1",
                params![id, effective_next_run, now_iso],
            )?;
        } else {
            self.connection.execute(
                "UPDATE watch_targets SET enabled = 0, updated_at = ?2 WHERE id = ?1",
                params![id, now_iso],
            )?;
        }
        self.get_watch_target(id)
    }

    pub fn set_watch_target_backfill_mode(
        &self,
        id: &str,
        mode: &str,
        now_iso: &str,
    ) -> Result<Option<WatchTargetRecord>, StorageError> {
        if !matches!(
            mode,
            WATCH_BACKFILL_IDLE | WATCH_BACKFILL_ACTIVE | WATCH_BACKFILL_COMPLETED
        ) {
            return Err(StorageError::InvalidMetadata(format!(
                "invalid watch backfill_mode: {mode}"
            )));
        }
        let affected = self.connection.execute(
            "UPDATE watch_targets SET backfill_mode = ?2, updated_at = ?3 WHERE id = ?1",
            params![id, mode, now_iso],
        )?;
        if affected == 0 {
            return Ok(None);
        }
        self.get_watch_target(id)
    }

    pub fn delete_watch_target(&self, id: &str) -> Result<bool, StorageError> {
        let affected = self
            .connection
            .execute("DELETE FROM watch_targets WHERE id = ?1", params![id])?;
        Ok(affected > 0)
    }

    pub fn apply_watch_target_run_update(
        &self,
        id: &str,
        update: &WatchTargetRunUpdate,
    ) -> Result<Option<WatchTargetRecord>, StorageError> {
        let Some(existing) = self.get_watch_target(id)? else {
            return Ok(None);
        };
        match update {
            WatchTargetRunUpdate::Succeeded {
                last_checked_at,
                latest_tweet_id,
                next_run_at,
                new_enqueued_count,
                batch_id,
                stop_reason,
                backfill_mode,
                updated_at,
            } => {
                let merged_seen = pick_newer_tweet_id(
                    existing.last_seen_tweet_id.as_deref(),
                    latest_tweet_id.as_deref(),
                );
                let next_backfill = backfill_mode.as_deref().unwrap_or(&existing.backfill_mode);
                self.connection.execute(
                    "UPDATE watch_targets SET \
                        last_seen_tweet_id = ?2, \
                        last_checked_at = ?3, \
                        next_run_at = ?4, \
                        consecutive_failures = 0, \
                        paused_reason = NULL, \
                        last_error_code = NULL, \
                        last_error_message = NULL, \
                        last_new_count = ?5, \
                        last_batch_id = COALESCE(?6, last_batch_id), \
                        last_stop_reason = ?7, \
                        backfill_mode = ?8, \
                        updated_at = ?9 \
                     WHERE id = ?1",
                    params![
                        id,
                        merged_seen,
                        last_checked_at,
                        next_run_at,
                        *new_enqueued_count as i64,
                        batch_id.as_deref(),
                        stop_reason.as_deref(),
                        next_backfill,
                        updated_at,
                    ],
                )?;
            }
            WatchTargetRunUpdate::Deferred {
                next_run_at,
                updated_at,
            } => {
                self.connection.execute(
                    "UPDATE watch_targets SET next_run_at = ?2, updated_at = ?3 WHERE id = ?1",
                    params![id, next_run_at, updated_at],
                )?;
            }
            WatchTargetRunUpdate::Failed {
                consecutive_failures,
                paused_reason,
                disable_target,
                next_run_at,
                error_code,
                error_message,
                batch_id,
                stop_reason,
                updated_at,
            } => {
                let next_enabled = if *disable_target {
                    0
                } else {
                    i64::from(existing.enabled)
                };
                self.connection.execute(
                    "UPDATE watch_targets SET \
                        enabled = ?2, \
                        consecutive_failures = ?3, \
                        paused_reason = ?4, \
                        next_run_at = ?5, \
                        last_error_code = ?6, \
                        last_error_message = ?7, \
                        last_batch_id = COALESCE(?8, last_batch_id), \
                        last_stop_reason = COALESCE(?9, last_stop_reason), \
                        updated_at = ?10 \
                     WHERE id = ?1",
                    params![
                        id,
                        next_enabled,
                        i64::from(*consecutive_failures),
                        paused_reason.as_deref(),
                        next_run_at.as_deref(),
                        error_code.as_deref(),
                        error_message.as_deref(),
                        batch_id.as_deref(),
                        stop_reason.as_deref(),
                        updated_at,
                    ],
                )?;
            }
        }
        self.get_watch_target(id)
    }

    pub fn record_watch_run(&self, run: &NewWatchRun) -> Result<WatchRunRecord, StorageError> {
        self.connection.execute(
            "INSERT INTO watch_runs ( \
                target_id, batch_id, trigger_kind, status, \
                discovered_count, new_enqueued_count, created_count, reused_count, skipped_count, \
                stop_reason, raw_records, parsed_records, rejected_records, filtered_records, \
                error_code, error_message, started_at, finished_at \
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)",
            params![
                run.target_id,
                run.batch_id.as_deref(),
                run.trigger_kind,
                run.status,
                run.discovered_count as i64,
                run.new_enqueued_count as i64,
                run.created_count as i64,
                run.reused_count as i64,
                run.skipped_count as i64,
                run.stop_reason.as_deref(),
                run.raw_records.map(|v| v as i64),
                run.parsed_records.map(|v| v as i64),
                run.rejected_records.map(|v| v as i64),
                run.filtered_records.map(|v| v as i64),
                run.error_code.as_deref(),
                run.error_message.as_deref(),
                run.started_at,
                run.finished_at,
            ],
        )?;
        let inserted_id = self.connection.last_insert_rowid();
        self.connection.execute(
            "DELETE FROM watch_runs \
             WHERE target_id = ?1 \
               AND id NOT IN ( \
                   SELECT id FROM watch_runs \
                   WHERE target_id = ?1 \
                   ORDER BY started_at DESC, id DESC \
                   LIMIT ?2 \
               )",
            params![run.target_id, WATCH_RUNS_RETENTION_LIMIT as i64],
        )?;
        let sql = format!("SELECT {WATCH_RUN_COLUMNS} FROM watch_runs WHERE id = ?1");
        self.connection
            .query_row(&sql, params![inserted_id], map_watch_run)
            .map_err(StorageError::from)
    }

    pub fn list_watch_runs(
        &self,
        target_id: Option<&str>,
        limit: u32,
    ) -> Result<Vec<WatchRunRecord>, StorageError> {
        let limit = i64::from(limit.clamp(1, 100));
        if let Some(target_id) = target_id {
            let sql = format!(
                "SELECT {WATCH_RUN_COLUMNS} FROM watch_runs \
                 WHERE target_id = ?1 \
                 ORDER BY started_at DESC, id DESC \
                 LIMIT ?2"
            );
            let mut statement = self.connection.prepare(&sql)?;
            let rows = statement
                .query_map(params![target_id, limit], map_watch_run)?
                .collect::<Result<Vec<_>, _>>()?;
            return Ok(rows);
        }
        let sql = format!(
            "SELECT {WATCH_RUN_COLUMNS} FROM watch_runs \
             ORDER BY started_at DESC, id DESC \
             LIMIT ?1"
        );
        let mut statement = self.connection.prepare(&sql)?;
        let rows = statement
            .query_map(params![limit], map_watch_run)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }
}

#[cfg(test)]
#[path = "watch_tests.rs"]
mod tests;
