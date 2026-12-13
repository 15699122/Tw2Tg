-- Persistent auto-tag rules (v0.4.0). Additive only: no existing table or row
-- is touched, so legacy databases migrate losslessly.
CREATE TABLE auto_tag_rules (
    id INTEGER PRIMARY KEY,
    kind TEXT NOT NULL CHECK (kind IN ('username', 'text_contains', 'text_regex', 'media_type')),
    pattern TEXT NOT NULL,
    tag TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    created_at TEXT NOT NULL,
    UNIQUE (kind, pattern, tag)
);
