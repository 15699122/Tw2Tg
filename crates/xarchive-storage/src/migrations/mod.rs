//! v0.5.0 database migration guardrails: pre-upgrade backup, idempotent
//! incremental column checks, legacy Telegram delivery flagging, and
//! `PRAGMA user_version` synchronization.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, Transaction};

use crate::StorageError;

/// Target SQLite `PRAGMA user_version` for Tw2TG v0.5.0 (matches migration 0023).
pub const TARGET_USER_VERSION: i64 = 23;
/// Migration number that introduces the v0.5.0 ledger & reconcile tables.
pub const V050_MIGRATION_VERSION: i64 = 23;

/// Read `PRAGMA user_version` from a SQLite connection.
pub fn read_user_version(connection: &Connection) -> Result<i64, StorageError> {
    Ok(connection.query_row("PRAGMA user_version", [], |row| row.get(0))?)
}

fn backup_timestamp_token() -> String {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    format!("{}_{:03}", duration.as_secs(), duration.subsec_millis())
}

/// Before executing any v0.5.0 DDL on an existing v0.4.x database file,
/// checkpoint WAL (TRUNCATE) and copy the database file (plus any remaining
/// `-wal`/`-shm` sidecar files) into a sibling `backups/` directory as
/// `<db_name>.v04.<timestamp>.bak`.
///
/// Returns `Ok(Some(backup_path))` when a backup was created, or `Ok(None)`
/// when the file does not need a v0.4 -> v0.5 backup (e.g. brand-new DB or
/// already upgraded).
pub(crate) fn backup_v04_database_before_upgrade(
    db_path: &Path,
    connection: &Connection,
    current_schema_version: i64,
    current_user_version: i64,
) -> Result<Option<PathBuf>, StorageError> {
    let needs_v050_upgrade = current_schema_version > 0
        && (current_schema_version < V050_MIGRATION_VERSION
            || current_user_version < TARGET_USER_VERSION);
    if !needs_v050_upgrade || !db_path.is_file() {
        return Ok(None);
    }

    // Flush WAL frames into the main DB file so the backup is self-contained.
    let _ = connection.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");

    let parent = db_path.parent().unwrap_or_else(|| Path::new("."));
    let backup_dir = parent.join("backups");
    fs::create_dir_all(&backup_dir)?;

    let file_name = db_path
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .unwrap_or("tw2tg.db");
    let token = backup_timestamp_token();
    let backup_name = format!("{file_name}.v04.{token}.bak");
    let backup_path = backup_dir.join(&backup_name);
    fs::copy(db_path, &backup_path)?;

    // Also copy `-wal` and `-shm` if they still exist after checkpoint.
    for suffix in ["-wal", "-shm"] {
        let sidecar = PathBuf::from(format!("{}{suffix}", db_path.display()));
        if sidecar.is_file() {
            let sidecar_backup = backup_dir.join(format!("{backup_name}{suffix}"));
            let _ = fs::copy(&sidecar, &sidecar_backup);
        }
    }

    Ok(Some(backup_path))
}

/// Inspect `PRAGMA table_info(tweets)` and idempotently add v0.5.0 columns
/// (`expected_media_count`, `legacy_unverified_tg`, `last_reconciled_at`).
fn ensure_tweets_v050_columns(tx: &Transaction<'_>) -> Result<(), StorageError> {
    let mut existing = HashSet::new();
    {
        let mut stmt = tx.prepare("PRAGMA table_info(tweets)")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(1))?;
        for col in rows {
            existing.insert(col?);
        }
    }

    if !existing.contains("expected_media_count") {
        tx.execute_batch(
            "ALTER TABLE tweets ADD COLUMN expected_media_count INTEGER NOT NULL DEFAULT 0;",
        )?;
    }
    if !existing.contains("legacy_unverified_tg") {
        tx.execute_batch(
            "ALTER TABLE tweets ADD COLUMN legacy_unverified_tg INTEGER NOT NULL DEFAULT 0;",
        )?;
    }
    if !existing.contains("last_reconciled_at") {
        tx.execute_batch("ALTER TABLE tweets ADD COLUMN last_reconciled_at TEXT;")?;
    }
    Ok(())
}

fn table_exists(tx: &Transaction<'_>, table_name: &str) -> Result<bool, StorageError> {
    let count: i64 = tx.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
        [table_name],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

/// Mark historical v0.4.x tweets that were recorded as "pushed to Telegram"
/// (in `telegram_outbox`, `telegram_send_attempts`, or `telegram_messages`)
/// without any `tg_deliveries` ledger row as `legacy_unverified_tg = 1`.
///
/// Strictly never fabricates `message_id = 0` rows in `tg_deliveries`.
fn backfill_legacy_unverified_tg(tx: &Transaction<'_>) -> Result<(), StorageError> {
    let mut clauses: Vec<&'static str> = Vec::new();
    if table_exists(tx, "telegram_outbox")? {
        clauses.push(
            "EXISTS (SELECT 1 FROM telegram_outbox o WHERE o.tweet_id = tweets.id AND o.state = 'SENT')",
        );
    }
    if table_exists(tx, "telegram_send_attempts")? {
        clauses.push(
            "EXISTS (SELECT 1 FROM telegram_send_attempts a WHERE a.tweet_id = tweets.id AND a.state = 'SENT')",
        );
    }
    if table_exists(tx, "telegram_messages")? {
        clauses.push("EXISTS (SELECT 1 FROM telegram_messages m WHERE m.tweet_id = tweets.id)");
    }
    if clauses.is_empty() {
        return Ok(());
    }
    let predicate = clauses.join(" OR ");
    let sql = format!(
        "UPDATE tweets
         SET legacy_unverified_tg = 1
         WHERE ({predicate})
           AND NOT EXISTS (
               SELECT 1 FROM tg_deliveries d
               WHERE d.tweet_id = tweets.tweet_id
           );"
    );
    tx.execute_batch(&sql)?;
    Ok(())
}

/// Backfill `tweets.expected_media_count` from existing `media` rows where still 0.
fn backfill_expected_media_count(tx: &Transaction<'_>) -> Result<(), StorageError> {
    if !table_exists(tx, "media")? {
        return Ok(());
    }
    tx.execute_batch(
        "UPDATE tweets
         SET expected_media_count = (
             SELECT COUNT(*) FROM media m WHERE m.tweet_id = tweets.id
         )
         WHERE expected_media_count = 0
           AND EXISTS (SELECT 1 FROM media m WHERE m.tweet_id = tweets.id);",
    )?;
    Ok(())
}

/// Run the v0.5.0 schema migration SQL, idempotent `tweets` columns, legacy
/// Telegram flag backfill, and `PRAGMA user_version` update inside the caller's
/// single atomic transaction.
pub(crate) fn apply_v050_upgrade_in_tx(
    tx: &Transaction<'_>,
    migration_sql: &str,
) -> Result<(), StorageError> {
    tx.execute_batch(migration_sql)?;
    ensure_tweets_v050_columns(tx)?;
    backfill_legacy_unverified_tg(tx)?;
    backfill_expected_media_count(tx)?;
    tx.execute_batch(&format!("PRAGMA user_version = {TARGET_USER_VERSION};"))?;
    Ok(())
}
