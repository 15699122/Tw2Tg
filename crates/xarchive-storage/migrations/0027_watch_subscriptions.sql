CREATE TABLE IF NOT EXISTS watch_targets (
    id TEXT PRIMARY KEY,
    username TEXT NOT NULL UNIQUE,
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
    updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_watch_targets_due
    ON watch_targets (enabled, next_run_at);

CREATE TABLE IF NOT EXISTS watch_runs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    target_id TEXT NOT NULL REFERENCES watch_targets(id) ON DELETE CASCADE,
    batch_id TEXT,
    trigger_kind TEXT NOT NULL,
    status TEXT NOT NULL,
    discovered_count INTEGER NOT NULL DEFAULT 0,
    new_enqueued_count INTEGER NOT NULL DEFAULT 0,
    error_code TEXT,
    error_message TEXT,
    started_at TEXT NOT NULL,
    finished_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_watch_runs_target_started
    ON watch_runs (target_id, started_at DESC, id DESC);
