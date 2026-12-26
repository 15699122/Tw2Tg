-- Multi-source Watch targets (account / bookmarks, reserving list).
-- Note: connection.rs disables PRAGMA foreign_keys before this transaction
-- and verifies PRAGMA foreign_key_check before re-enabling so rebuilding
-- watch_targets never triggers ON DELETE CASCADE on watch_runs.

CREATE TABLE watch_targets_v2 (
    id TEXT PRIMARY KEY,
    source_type TEXT NOT NULL DEFAULT 'account',
    source_key TEXT NOT NULL,
    username TEXT NOT NULL,
    profile_url TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT 1,
    interval_minutes INTEGER NOT NULL DEFAULT 60,
    include_reposts INTEGER NOT NULL DEFAULT 0,
    include_without_media INTEGER NOT NULL DEFAULT 0,
    media_kind TEXT,
    tags_json TEXT NOT NULL DEFAULT '[]',
    browser TEXT,
    profile TEXT,
    last_seen_tweet_id TEXT,
    last_checked_at TEXT,
    next_run_at TEXT,
    consecutive_failures INTEGER NOT NULL DEFAULT 0,
    paused_reason TEXT,
    last_error_code TEXT,
    last_error_message TEXT,
    last_new_count INTEGER NOT NULL DEFAULT 0,
    last_batch_id TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    UNIQUE(source_type, source_key)
);

INSERT INTO watch_targets_v2 (
    id, source_type, source_key, username, profile_url, enabled,
    interval_minutes, include_reposts, include_without_media, media_kind,
    tags_json, browser, profile, last_seen_tweet_id, last_checked_at,
    next_run_at, consecutive_failures, paused_reason, last_error_code,
    last_error_message, last_new_count, last_batch_id, created_at, updated_at
)
SELECT
    id, 'account', username, username, profile_url, enabled,
    interval_minutes, include_reposts, include_without_media, media_kind,
    tags_json, browser, profile, last_seen_tweet_id, last_checked_at,
    next_run_at, consecutive_failures, paused_reason, last_error_code,
    last_error_message, last_new_count, last_batch_id, created_at, updated_at
FROM watch_targets;

DROP TABLE watch_targets;
ALTER TABLE watch_targets_v2 RENAME TO watch_targets;

CREATE INDEX IF NOT EXISTS idx_watch_targets_due
    ON watch_targets (enabled, next_run_at);

CREATE INDEX IF NOT EXISTS idx_watch_targets_source
    ON watch_targets (source_type, source_key);
