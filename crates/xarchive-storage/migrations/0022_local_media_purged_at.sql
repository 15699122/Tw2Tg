-- Track when local media files for a confirmed Telegram-delivered tweet were
-- intentionally purged while retaining database metadata, tags, and Telegram
-- message references.

ALTER TABLE tweets ADD COLUMN local_media_purged_at TEXT;
