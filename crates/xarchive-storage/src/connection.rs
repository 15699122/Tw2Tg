//! Connection opening and migration assembly for the archive database.
//!
//! This module owns exactly two things: how a SQLite connection is opened, and
//! the ordered migration list applied to it. It contains no schema logic of its
//! own — the SQL lives in `migrations/` and the order below is the contract.
//! Changing the order, or inserting a migration, is a schema decision and needs
//! its own review; this module must not acquire query or domain behaviour.

use rusqlite::Connection;
use std::path::Path;

use crate::StorageError;
use crate::migrations::{
    TARGET_USER_VERSION, V050_MIGRATION_VERSION, apply_v050_upgrade_in_tx,
    backup_v04_database_before_upgrade, read_user_version,
};

pub(crate) const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/0001_initial.sql"),
    include_str!("../migrations/0002_telegram_send_state.sql"),
    include_str!("../migrations/0003_quote_reply_relationships.sql"),
    include_str!("../migrations/0004_archive_job_requests.sql"),
    include_str!("../migrations/0005_account_batches.sql"),
    include_str!("../migrations/0006_batch_discovery_paused.sql"),
    include_str!("../migrations/0007_telegram_outbox.sql"),
    include_str!("../migrations/0008_telegram_outbox_snapshot.sql"),
    include_str!("../migrations/0009_telegram_archive_intents.sql"),
    include_str!("../migrations/0010_telegram_credential_generations.sql"),
    include_str!("../migrations/0011_telegram_resume_authorizations.sql"),
    include_str!("../migrations/0012_telegram_rotation_decisions.sql"),
    include_str!("../migrations/0013_telegram_claim_generation.sql"),
    include_str!("../migrations/0014_download_task_metrics.sql"),
    include_str!("../migrations/0015_batch_output_snapshot.sql"),
    include_str!("../migrations/0016_archive_recovery_journal.sql"),
    include_str!("../migrations/0017_archive_recovery_v2.sql"),
    include_str!("../migrations/0018_archive_recovery_v2_candidate.sql"),
    include_str!("../migrations/0019_batch_downloader_arguments.sql"),
    include_str!("../migrations/0020_record_exchange_ledger.sql"),
    include_str!("../migrations/0021_auto_tag_rules.sql"),
    include_str!("../migrations/0022_local_media_purged_at.sql"),
    include_str!("../migrations/0023_v050_ledger_and_reconcile.sql"),
    include_str!("../migrations/0024_auto_tag_rule_routing.sql"),
    include_str!("../migrations/0025_tweets_fts5.sql"),
    include_str!("../migrations/0026_media_content_dedup.sql"),
    include_str!("../migrations/0027_watch_subscriptions.sql"),
    include_str!("../migrations/0028_watch_sources.sql"),
    include_str!("../migrations/0029_watch_run_diagnostics_and_backfill.sql"),
];

/// Open a database file and bring it up to the current schema version.
pub(crate) fn open(path: impl AsRef<Path>) -> Result<Connection, StorageError> {
    let path = path.as_ref();
    let connection = Connection::open(path)?;
    prepare_with_path(connection, Some(path))
}

/// Open an in-memory database for tests and ephemeral callers.
pub(crate) fn open_in_memory() -> Result<Connection, StorageError> {
    prepare_with_path(Connection::open_in_memory()?, None)
}

/// Apply the connection pragmas and every migration this build knows about.
///
/// Each migration runs in its own transaction and records its version, so a
/// reopen skips the versions already applied and a failed migration leaves the
/// database at the last applied version rather than a partial one.
#[allow(dead_code)]
pub(crate) fn prepare(connection: Connection) -> Result<Connection, StorageError> {
    prepare_with_path(connection, None)
}

fn prepare_with_path(
    connection: Connection,
    db_path: Option<&Path>,
) -> Result<Connection, StorageError> {
    connection.execute_batch(
        "PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;",
    )?;
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL);",
    )?;
    let current_version: i64 = connection.query_row(
        "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
        [],
        |row| row.get(0),
    )?;
    let current_user_version = read_user_version(&connection)?;

    if let Some(path) = db_path {
        backup_v04_database_before_upgrade(
            path,
            &connection,
            current_version,
            current_user_version,
        )?;
    }

    for (index, migration) in MIGRATIONS.iter().enumerate() {
        let version = (index + 1) as i64;
        if current_version >= version {
            continue;
        }
        if version == 28 {
            // SQLite ignores `PRAGMA foreign_keys = OFF` inside a transaction;
            // disable it outside so rebuilding `watch_targets` never cascades
            // into `watch_runs`, then verify referential integrity before commit.
            connection.execute_batch("PRAGMA foreign_keys = OFF;")?;
            let result = (|| -> Result<(), StorageError> {
                let transaction = connection.unchecked_transaction()?;
                transaction.execute_batch(migration)?;
                let mut fk_stmt = transaction.prepare("PRAGMA foreign_key_check")?;
                let violations = fk_stmt
                    .query_map([], |row| row.get::<_, String>(0))?
                    .collect::<Result<Vec<_>, _>>()?;
                drop(fk_stmt);
                if !violations.is_empty() {
                    return Err(StorageError::InvalidState(format!(
                        "foreign key violation after migration 0028: {violations:?}"
                    )));
                }
                transaction.execute(
                    "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
                    [version],
                )?;
                transaction.commit()?;
                Ok(())
            })();
            let _ = connection.execute_batch("PRAGMA foreign_keys = ON;");
            result?;
            continue;
        }
        let transaction = connection.unchecked_transaction()?;
        if version == V050_MIGRATION_VERSION {
            apply_v050_upgrade_in_tx(&transaction, migration)?;
        } else {
            if version == 25 {
                ensure_column_exists(&transaction, "tweets", "reply_to_tweet_id", "TEXT")?;
                ensure_column_exists(&transaction, "tweets", "quoted_tweet_id", "TEXT")?;
            }
            transaction.execute_batch(migration)?;
        }
        transaction.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
            [version],
        )?;
        transaction.commit()?;
    }

    if read_user_version(&connection)? < TARGET_USER_VERSION {
        let transaction = connection.unchecked_transaction()?;
        transaction.execute_batch(&format!("PRAGMA user_version = {TARGET_USER_VERSION};"))?;
        transaction.commit()?;
    }

    Ok(connection)
}

fn ensure_column_exists(
    transaction: &rusqlite::Transaction<'_>,
    table: &str,
    column: &str,
    sql_type: &str,
) -> Result<(), StorageError> {
    let mut stmt = transaction.prepare(&format!("PRAGMA table_info({table})"))?;
    let exists = stmt
        .query_map([], |row| row.get::<_, String>(1))?
        .collect::<Result<Vec<_>, _>>()?
        .iter()
        .any(|name| name == column);
    drop(stmt);
    if !exists {
        transaction.execute_batch(&format!(
            "ALTER TABLE {table} ADD COLUMN {column} {sql_type};"
        ))?;
    }
    Ok(())
}
