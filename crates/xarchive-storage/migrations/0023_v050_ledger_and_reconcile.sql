-- Tw2TG v0.5.0: three-layer ledger (media_assets, tg_deliveries) and
-- reconciliation/sync tables (reconcile_runs, reconcile_issues, remote_sync_cursors).
--
-- Additive by design: all v0.4.x tables (tweets, media, jobs, telegram_outbox,
-- telegram_send_attempts, telegram_messages, tags, auto_tag_rules, etc.) remain
-- intact. Incremental columns on `tweets` (expected_media_count,
-- legacy_unverified_tg, last_reconciled_at) are added idempotently via
-- PRAGMA table_info in `migrations::apply_v050_upgrade_in_tx`.

CREATE TABLE IF NOT EXISTS media_assets (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    tweet_id        TEXT    NOT NULL,
    media_index     INTEGER NOT NULL,
    media_type      TEXT    NOT NULL,   -- 'photo' | 'video' | 'gif'
    source_url      TEXT,
    local_rel_path  TEXT,               -- POSIX relative path from download root ('/' separated)
    file_size       INTEGER,
    sha256          TEXT,               -- NULL during fast rebuild; lazily backfilled on demand
    width           INTEGER,
    height          INTEGER,
    duration_ms     INTEGER,
    local_state     TEXT    NOT NULL DEFAULT 'present', -- 'present' | 'missing' | 'corrupted'
    created_at      TEXT    NOT NULL,
    updated_at      TEXT    NOT NULL,
    UNIQUE(tweet_id, media_index)
);
CREATE INDEX IF NOT EXISTS idx_media_assets_tweet ON media_assets(tweet_id);
CREATE INDEX IF NOT EXISTS idx_media_assets_sha256 ON media_assets(sha256) WHERE sha256 IS NOT NULL;

CREATE TABLE IF NOT EXISTS tg_deliveries (
    id                    INTEGER PRIMARY KEY AUTOINCREMENT,
    tweet_id              TEXT    NOT NULL,
    media_asset_id        INTEGER,
    chat_id               TEXT    NOT NULL,
    message_id            INTEGER NOT NULL,
    media_group_id        TEXT,
    group_chunk_index     INTEGER NOT NULL DEFAULT 0,
    is_caption_carrier    INTEGER NOT NULL DEFAULT 0, -- 1 = album first message carrying caption
    upload_mode           TEXT    NOT NULL,           -- 'photo' | 'video' | 'document' | 'animation' | 'text'
    file_unique_id        TEXT,
    caption_template_ver  TEXT,
    delivery_state        TEXT    NOT NULL DEFAULT 'active', -- 'active' | 'deleted_remote' | 'duplicate_marked' | 'superseded'
    source                TEXT    NOT NULL DEFAULT 'bot_push', -- 'bot_push' | 'reconcile_import'
    sent_at               TEXT    NOT NULL,
    last_verified_at      TEXT,
    FOREIGN KEY(media_asset_id) REFERENCES media_assets(id) ON DELETE SET NULL,
    UNIQUE(chat_id, message_id)
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_tg_active_asset_delivery
ON tg_deliveries(chat_id, media_asset_id)
WHERE delivery_state = 'active' AND media_asset_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_tg_deliveries_tweet_chat ON tg_deliveries(tweet_id, chat_id);
CREATE INDEX IF NOT EXISTS idx_tg_deliveries_group ON tg_deliveries(chat_id, media_group_id)
WHERE media_group_id IS NOT NULL;

CREATE TABLE IF NOT EXISTS reconcile_runs (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    chat_id         TEXT    NOT NULL,
    provider_type   TEXT    NOT NULL,
    source_label    TEXT,
    missing_count   INTEGER NOT NULL DEFAULT 0,
    partial_count   INTEGER NOT NULL DEFAULT 0,
    duplicate_count INTEGER NOT NULL DEFAULT 0,
    orphan_count    INTEGER NOT NULL DEFAULT 0,
    created_at      TEXT    NOT NULL
);

CREATE TABLE IF NOT EXISTS reconcile_issues (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    run_id       INTEGER NOT NULL,
    issue_type   TEXT    NOT NULL,
    tweet_id     TEXT,
    chat_id      TEXT    NOT NULL,
    payload_json TEXT,
    resolution   TEXT,
    FOREIGN KEY(run_id) REFERENCES reconcile_runs(id) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS idx_reconcile_issues_run ON reconcile_issues(run_id);

CREATE TABLE IF NOT EXISTS remote_sync_cursors (
    chat_id            TEXT    NOT NULL,
    provider_type      TEXT    NOT NULL,
    last_synced_msg_id INTEGER NOT NULL DEFAULT 0,
    updated_at         TEXT    NOT NULL,
    PRIMARY KEY (chat_id, provider_type)
);
