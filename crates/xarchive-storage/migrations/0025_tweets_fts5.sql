-- Phase 2: SQLite FTS5 full-text search index for archived tweets.
--
-- Uses `trigram` tokenizer to support English, Chinese and Japanese substring
-- search natively. Queries with terms shorter than 3 characters or FTS syntax
-- characters fall back cleanly to escaped LIKE queries in `database/library.rs`.

CREATE VIRTUAL TABLE IF NOT EXISTS tweets_fts USING fts5(
    tweet_id,
    text,
    username,
    display_name,
    tags_text,
    quote_reply_text,
    tokenize = 'trigram'
);

CREATE TRIGGER IF NOT EXISTS trg_tweets_fts_insert
AFTER INSERT ON tweets
WHEN NEW.archived_at IS NOT NULL
BEGIN
    DELETE FROM tweets_fts WHERE rowid = NEW.id;
    INSERT INTO tweets_fts(rowid, tweet_id, text, username, display_name, tags_text, quote_reply_text)
    SELECT
        t.id,
        t.tweet_id,
        COALESCE(t.text, ''),
        COALESCE((SELECT un.username FROM user_names un WHERE un.user_id = t.user_id ORDER BY un.id DESC LIMIT 1), ''),
        COALESCE((SELECT un.display_name FROM user_names un WHERE un.user_id = t.user_id ORDER BY un.id DESC LIMIT 1), ''),
        COALESCE((SELECT GROUP_CONCAT(tg.name, ' ') FROM tweet_tags tt JOIN tags tg ON tg.id = tt.tag_id WHERE tt.tweet_id = t.id), ''),
        TRIM(
            COALESCE(t.reply_to_tweet_id, '') || ' ' ||
            COALESCE((SELECT rt.text FROM tweets rt WHERE rt.tweet_id = t.reply_to_tweet_id LIMIT 1), '') || ' ' ||
            COALESCE(t.quoted_tweet_id, '') || ' ' ||
            COALESCE((SELECT qt.text FROM tweets qt WHERE qt.tweet_id = t.quoted_tweet_id LIMIT 1), '')
        )
    FROM tweets t
    WHERE t.id = NEW.id;
END;

CREATE TRIGGER IF NOT EXISTS trg_tweets_fts_update
AFTER UPDATE OF text, user_id, reply_to_tweet_id, quoted_tweet_id, archived_at ON tweets
BEGIN
    DELETE FROM tweets_fts WHERE rowid = NEW.id;
    INSERT INTO tweets_fts(rowid, tweet_id, text, username, display_name, tags_text, quote_reply_text)
    SELECT
        t.id,
        t.tweet_id,
        COALESCE(t.text, ''),
        COALESCE((SELECT un.username FROM user_names un WHERE un.user_id = t.user_id ORDER BY un.id DESC LIMIT 1), ''),
        COALESCE((SELECT un.display_name FROM user_names un WHERE un.user_id = t.user_id ORDER BY un.id DESC LIMIT 1), ''),
        COALESCE((SELECT GROUP_CONCAT(tg.name, ' ') FROM tweet_tags tt JOIN tags tg ON tg.id = tt.tag_id WHERE tt.tweet_id = t.id), ''),
        TRIM(
            COALESCE(t.reply_to_tweet_id, '') || ' ' ||
            COALESCE((SELECT rt.text FROM tweets rt WHERE rt.tweet_id = t.reply_to_tweet_id LIMIT 1), '') || ' ' ||
            COALESCE(t.quoted_tweet_id, '') || ' ' ||
            COALESCE((SELECT qt.text FROM tweets qt WHERE qt.tweet_id = t.quoted_tweet_id LIMIT 1), '')
        )
    FROM tweets t
    WHERE t.id = NEW.id
      AND t.archived_at IS NOT NULL;
END;

CREATE TRIGGER IF NOT EXISTS trg_tweets_fts_delete
AFTER DELETE ON tweets
BEGIN
    DELETE FROM tweets_fts WHERE rowid = OLD.id;
END;

CREATE TRIGGER IF NOT EXISTS trg_tweet_tags_fts_insert
AFTER INSERT ON tweet_tags
BEGIN
    DELETE FROM tweets_fts WHERE rowid = NEW.tweet_id;
    INSERT INTO tweets_fts(rowid, tweet_id, text, username, display_name, tags_text, quote_reply_text)
    SELECT
        t.id,
        t.tweet_id,
        COALESCE(t.text, ''),
        COALESCE((SELECT un.username FROM user_names un WHERE un.user_id = t.user_id ORDER BY un.id DESC LIMIT 1), ''),
        COALESCE((SELECT un.display_name FROM user_names un WHERE un.user_id = t.user_id ORDER BY un.id DESC LIMIT 1), ''),
        COALESCE((SELECT GROUP_CONCAT(tg.name, ' ') FROM tweet_tags tt JOIN tags tg ON tg.id = tt.tag_id WHERE tt.tweet_id = t.id), ''),
        TRIM(
            COALESCE(t.reply_to_tweet_id, '') || ' ' ||
            COALESCE((SELECT rt.text FROM tweets rt WHERE rt.tweet_id = t.reply_to_tweet_id LIMIT 1), '') || ' ' ||
            COALESCE(t.quoted_tweet_id, '') || ' ' ||
            COALESCE((SELECT qt.text FROM tweets qt WHERE qt.tweet_id = t.quoted_tweet_id LIMIT 1), '')
        )
    FROM tweets t
    WHERE t.id = NEW.tweet_id
      AND t.archived_at IS NOT NULL;
END;

CREATE TRIGGER IF NOT EXISTS trg_tweet_tags_fts_delete
AFTER DELETE ON tweet_tags
BEGIN
    DELETE FROM tweets_fts WHERE rowid = OLD.tweet_id;
    INSERT INTO tweets_fts(rowid, tweet_id, text, username, display_name, tags_text, quote_reply_text)
    SELECT
        t.id,
        t.tweet_id,
        COALESCE(t.text, ''),
        COALESCE((SELECT un.username FROM user_names un WHERE un.user_id = t.user_id ORDER BY un.id DESC LIMIT 1), ''),
        COALESCE((SELECT un.display_name FROM user_names un WHERE un.user_id = t.user_id ORDER BY un.id DESC LIMIT 1), ''),
        COALESCE((SELECT GROUP_CONCAT(tg.name, ' ') FROM tweet_tags tt JOIN tags tg ON tg.id = tt.tag_id WHERE tt.tweet_id = t.id), ''),
        TRIM(
            COALESCE(t.reply_to_tweet_id, '') || ' ' ||
            COALESCE((SELECT rt.text FROM tweets rt WHERE rt.tweet_id = t.reply_to_tweet_id LIMIT 1), '') || ' ' ||
            COALESCE(t.quoted_tweet_id, '') || ' ' ||
            COALESCE((SELECT qt.text FROM tweets qt WHERE qt.tweet_id = t.quoted_tweet_id LIMIT 1), '')
        )
    FROM tweets t
    WHERE t.id = OLD.tweet_id
      AND t.archived_at IS NOT NULL;
END;

CREATE TRIGGER IF NOT EXISTS trg_tags_fts_update
AFTER UPDATE OF name ON tags
BEGIN
    DELETE FROM tweets_fts
    WHERE rowid IN (SELECT tt.tweet_id FROM tweet_tags tt WHERE tt.tag_id = NEW.id);
    INSERT INTO tweets_fts(rowid, tweet_id, text, username, display_name, tags_text, quote_reply_text)
    SELECT
        t.id,
        t.tweet_id,
        COALESCE(t.text, ''),
        COALESCE((SELECT un.username FROM user_names un WHERE un.user_id = t.user_id ORDER BY un.id DESC LIMIT 1), ''),
        COALESCE((SELECT un.display_name FROM user_names un WHERE un.user_id = t.user_id ORDER BY un.id DESC LIMIT 1), ''),
        COALESCE((SELECT GROUP_CONCAT(tg.name, ' ') FROM tweet_tags tt JOIN tags tg ON tg.id = tt.tag_id WHERE tt.tweet_id = t.id), ''),
        TRIM(
            COALESCE(t.reply_to_tweet_id, '') || ' ' ||
            COALESCE((SELECT rt.text FROM tweets rt WHERE rt.tweet_id = t.reply_to_tweet_id LIMIT 1), '') || ' ' ||
            COALESCE(t.quoted_tweet_id, '') || ' ' ||
            COALESCE((SELECT qt.text FROM tweets qt WHERE qt.tweet_id = t.quoted_tweet_id LIMIT 1), '')
        )
    FROM tweets t
    WHERE t.archived_at IS NOT NULL
      AND t.id IN (SELECT tt.tweet_id FROM tweet_tags tt WHERE tt.tag_id = NEW.id);
END;

CREATE TRIGGER IF NOT EXISTS trg_user_names_fts_insert
AFTER INSERT ON user_names
BEGIN
    DELETE FROM tweets_fts
    WHERE rowid IN (SELECT t.id FROM tweets t WHERE t.user_id = NEW.user_id);
    INSERT INTO tweets_fts(rowid, tweet_id, text, username, display_name, tags_text, quote_reply_text)
    SELECT
        t.id,
        t.tweet_id,
        COALESCE(t.text, ''),
        COALESCE((SELECT un.username FROM user_names un WHERE un.user_id = t.user_id ORDER BY un.id DESC LIMIT 1), ''),
        COALESCE((SELECT un.display_name FROM user_names un WHERE un.user_id = t.user_id ORDER BY un.id DESC LIMIT 1), ''),
        COALESCE((SELECT GROUP_CONCAT(tg.name, ' ') FROM tweet_tags tt JOIN tags tg ON tg.id = tt.tag_id WHERE tt.tweet_id = t.id), ''),
        TRIM(
            COALESCE(t.reply_to_tweet_id, '') || ' ' ||
            COALESCE((SELECT rt.text FROM tweets rt WHERE rt.tweet_id = t.reply_to_tweet_id LIMIT 1), '') || ' ' ||
            COALESCE(t.quoted_tweet_id, '') || ' ' ||
            COALESCE((SELECT qt.text FROM tweets qt WHERE qt.tweet_id = t.quoted_tweet_id LIMIT 1), '')
        )
    FROM tweets t
    WHERE t.user_id = NEW.user_id
      AND t.archived_at IS NOT NULL;
END;

CREATE TRIGGER IF NOT EXISTS trg_user_names_fts_update
AFTER UPDATE OF username, display_name ON user_names
BEGIN
    DELETE FROM tweets_fts
    WHERE rowid IN (SELECT t.id FROM tweets t WHERE t.user_id = NEW.user_id);
    INSERT INTO tweets_fts(rowid, tweet_id, text, username, display_name, tags_text, quote_reply_text)
    SELECT
        t.id,
        t.tweet_id,
        COALESCE(t.text, ''),
        COALESCE((SELECT un.username FROM user_names un WHERE un.user_id = t.user_id ORDER BY un.id DESC LIMIT 1), ''),
        COALESCE((SELECT un.display_name FROM user_names un WHERE un.user_id = t.user_id ORDER BY un.id DESC LIMIT 1), ''),
        COALESCE((SELECT GROUP_CONCAT(tg.name, ' ') FROM tweet_tags tt JOIN tags tg ON tg.id = tt.tag_id WHERE tt.tweet_id = t.id), ''),
        TRIM(
            COALESCE(t.reply_to_tweet_id, '') || ' ' ||
            COALESCE((SELECT rt.text FROM tweets rt WHERE rt.tweet_id = t.reply_to_tweet_id LIMIT 1), '') || ' ' ||
            COALESCE(t.quoted_tweet_id, '') || ' ' ||
            COALESCE((SELECT qt.text FROM tweets qt WHERE qt.tweet_id = t.quoted_tweet_id LIMIT 1), '')
        )
    FROM tweets t
    WHERE t.user_id = NEW.user_id
      AND t.archived_at IS NOT NULL;
END;

-- One-time backfill for pre-existing archived tweets.
DELETE FROM tweets_fts;
INSERT INTO tweets_fts(rowid, tweet_id, text, username, display_name, tags_text, quote_reply_text)
SELECT
    t.id,
    t.tweet_id,
    COALESCE(t.text, ''),
    COALESCE((SELECT un.username FROM user_names un WHERE un.user_id = t.user_id ORDER BY un.id DESC LIMIT 1), ''),
    COALESCE((SELECT un.display_name FROM user_names un WHERE un.user_id = t.user_id ORDER BY un.id DESC LIMIT 1), ''),
    COALESCE((SELECT GROUP_CONCAT(tg.name, ' ') FROM tweet_tags tt JOIN tags tg ON tg.id = tt.tag_id WHERE tt.tweet_id = t.id), ''),
    TRIM(
        COALESCE(t.reply_to_tweet_id, '') || ' ' ||
        COALESCE((SELECT rt.text FROM tweets rt WHERE rt.tweet_id = t.reply_to_tweet_id LIMIT 1), '') || ' ' ||
        COALESCE(t.quoted_tweet_id, '') || ' ' ||
        COALESCE((SELECT qt.text FROM tweets qt WHERE qt.tweet_id = t.quoted_tweet_id LIMIT 1), '')
    )
FROM tweets t
WHERE t.archived_at IS NOT NULL;
