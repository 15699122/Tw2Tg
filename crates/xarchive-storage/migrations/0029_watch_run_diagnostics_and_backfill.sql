-- Watch run granular diagnostics and bookmarks historical backfill state.

ALTER TABLE watch_runs ADD COLUMN created_count INTEGER NOT NULL DEFAULT 0;
ALTER TABLE watch_runs ADD COLUMN reused_count INTEGER NOT NULL DEFAULT 0;
ALTER TABLE watch_runs ADD COLUMN skipped_count INTEGER NOT NULL DEFAULT 0;
ALTER TABLE watch_runs ADD COLUMN stop_reason TEXT;
ALTER TABLE watch_runs ADD COLUMN raw_records INTEGER;
ALTER TABLE watch_runs ADD COLUMN parsed_records INTEGER;
ALTER TABLE watch_runs ADD COLUMN rejected_records INTEGER;
ALTER TABLE watch_runs ADD COLUMN filtered_records INTEGER;

ALTER TABLE watch_targets ADD COLUMN backfill_mode TEXT NOT NULL DEFAULT 'idle';
ALTER TABLE watch_targets ADD COLUMN last_stop_reason TEXT;
