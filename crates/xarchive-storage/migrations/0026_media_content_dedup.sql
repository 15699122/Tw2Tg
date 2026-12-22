ALTER TABLE media ADD COLUMN content_link_group TEXT;

CREATE INDEX IF NOT EXISTS idx_media_sha256_lookup
    ON media(sha256, tweet_id)
    WHERE sha256 IS NOT NULL AND sha256 != '';

CREATE INDEX IF NOT EXISTS idx_media_link_group
    ON media(content_link_group)
    WHERE content_link_group IS NOT NULL;
