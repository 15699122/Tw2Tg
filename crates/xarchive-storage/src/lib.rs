//! SQLite persistence and local file storage for the Desktop application.

mod archive_recovery;
mod archive_recovery_manifest;
mod archive_service;
mod database {
    pub mod auto_tags;
    pub mod batches;
    pub mod jobs;
    pub mod ledger;
    pub mod library;
    pub mod settings;
    pub mod tags;
    pub mod telegram;
    pub mod telegram_outbox;
    pub mod tweets;
    pub mod users;
    pub mod watch;
}
mod archive_completeness;
pub mod asset_scanner;
mod connection;
mod error;
mod file_store;
mod metadata;
mod migration_snapshot;
pub mod migrations;
mod models;
mod naming;
pub mod reconcile;
pub mod record_evidence;
pub mod record_import;
mod recovery_candidate;
mod telegram_archive_intents;
mod telegram_credentials;
pub mod workflow_bridge;

pub use archive_completeness::{
    ArchiveCompleteness, ArchiveCompletenessOptions, CompletenessIssue,
    evaluate_archive_completeness, safe_media_path,
};
pub use archive_recovery::{
    ArchiveCancellationDecision, ArchiveRecoveryContract, ArchiveRecoveryDispatch,
    ArchiveRecoveryManifestV2Record, ArchiveRecoveryPhase,
};
pub use archive_recovery_manifest::{
    ArchiveRecoveryManifestV2, ArchiveRecoveryMediaFact, ArchiveRenamePlan, MetadataExportSelection,
};
pub use archive_service::{
    ArchivePreview, ArchiveRecoveryFailpoint, ArchiveService, MediaDedupBackfillReport,
    MediaDedupReport, SidecarArchiveRequest,
};
pub use asset_scanner::{
    AssetScanReport, compute_media_asset_sha256_lazy, normalize_media_type, normalize_rel_path,
    normalize_rel_path_str, rebuild_media_assets, refresh_media_assets_local_state,
    resolve_asset_path,
};
pub use database::auto_tags::{
    AutoTagApplyReport, AutoTagRule, TagCount, TelegramCaptionSyncTarget, TelegramRouteTarget,
};
pub use database::batches::{
    AccountBatchSummary, BatchCandidateRecord, BatchCounts, BatchNamingMode, BatchOutputSettings,
    CreateAccountBatch, NewBatchCandidate,
};
pub use database::ledger::{
    DELIVERY_SOURCE_BOT_PUSH, DELIVERY_SOURCE_RECONCILE_IMPORT, DELIVERY_STATE_ACTIVE,
    DELIVERY_STATE_DELETED_REMOTE, DELIVERY_STATE_DUPLICATE_MARKED, DELIVERY_STATE_SUPERSEDED,
    LOCAL_STATE_CORRUPTED, LOCAL_STATE_MISSING, LOCAL_STATE_PRESENT, MediaAssetRecord,
    NewReconcileIssue, NewReconcileRun, NewTgDelivery, ReconcileIssueRecord, ReconcileRunRecord,
    RemoteSyncCursor, TgDeliveryRecord, TweetLedgerFlags, UpsertMediaAsset,
};
pub use database::library::{
    ArchivedLibraryCard, ArchivedLibraryDetail, ArchivedLibraryFilter, ArchivedLibraryMediaItem,
    ArchivedLibraryPage, ArchivedQuotedRef, ArchivedTweetContext, AuthorStorageStat,
    KnownBatchAccount, LibraryStorageStats, PurgeCandidateMediaItem, PurgeCandidateTweet,
    TelegramLibraryFilter,
};
pub use database::watch::{
    DEFAULT_TRANSIENT_FAILURE_COOLDOWN_MINUTES, DEFAULT_TRANSIENT_FAILURE_STORM_THRESHOLD,
    MAX_RECENT_ARCHIVED_TWEET_IDS, MAX_WATCH_TARGET_INTERVAL_MINUTES,
    MIN_WATCH_TARGET_INTERVAL_MINUTES, NewWatchRun, PERMANENT_WATCH_FAILURE_CODES,
    UpsertWatchTarget, WATCH_BACKFILL_ACTIVE, WATCH_BACKFILL_COMPLETED, WATCH_BACKFILL_IDLE,
    WATCH_BOOKMARKS_ID, WATCH_BOOKMARKS_URL, WATCH_RUNS_RETENTION_LIMIT, WATCH_SOURCE_ACCOUNT,
    WATCH_SOURCE_BOOKMARKS, WatchRunRecord, WatchTargetRecord, WatchTargetRunUpdate,
    normalize_watch_source, normalize_watch_username, pick_newer_tweet_id,
};
pub use error::StorageError;
pub use file_store::{DedupOutcome, FileStore};
pub use metadata::build_archive_metadata;
pub use migration_snapshot::{
    MigrationImportReport, MigrationSnapshotSummary, SETTING_MIGRATION_AUTO_SYNC,
    SETTING_MIGRATION_IGNORED_ID, SETTING_MIGRATION_LAST_IMPORTED_ID, V04ToV05SnapshotAdapter,
    build_migration_snapshot_envelope, compute_migration_payload_sha256, migration_manifest_path,
    migration_snapshot_path, read_and_verify_migration_snapshot, write_migration_snapshot_atomic,
};
pub use models::{
    ArchivedMediaFact, JobDownloadMetrics, JobEventRecord, JobMetrics, JobSummary, PagedJobs,
    SettingEntry, TelegramArchiveIntentRecord, TweetArchiveFacts, TweetRelationships,
    UserNameSummary, UserProfileFile, UserProfileSnapshot, UserSummary,
};
pub use naming::{
    plan_archive_media_renames, render_archive_metadata_paths, render_media_filenames,
};
pub use reconcile::{
    DesktopResultJsonProvider, GroupOrigin, KnownDeliveryAnchor, RemoteMediaGroup,
    build_reconcile_retry_candidates, export_reconcile_report_to_file,
    export_reconcile_report_to_string, extract_tweet_ids_from_text, group_remote_messages,
    normalize_telegram_chat_id, parse_desktop_result_json, reconcile_channel, reconcile_snapshot,
};

use rusqlite::Connection;
use std::path::Path;

pub struct Database {
    connection: Connection,
}

impl Database {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        Ok(Self {
            connection: connection::open(path)?,
        })
    }

    pub fn open_in_memory() -> Result<Self, StorageError> {
        Ok(Self {
            connection: connection::open_in_memory()?,
        })
    }

    /// Execute a narrow database operation for crate consumers that need a
    /// transactional recovery/state repair unsupported by the public API.
    pub fn execute_batch(&self, sql: &str) -> Result<(), StorageError> {
        self.connection.execute_batch(sql)?;
        Ok(())
    }

    /// Test-only access to the underlying connection for starting transactions.
    #[cfg(test)]
    pub(crate) fn connection_for_test(&self) -> &Connection {
        &self.connection
    }
}

#[cfg(test)]
mod tests;
