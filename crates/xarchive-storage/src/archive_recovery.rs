use crate::archive_recovery_manifest::ArchiveRecoveryManifestV2;
use crate::{Database, StorageError};
use rusqlite::OptionalExtension;
use sha2::Digest;
use xarchive_core::ArchiveMetadata;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveRecoveryContract {
    InternalRenameV2,
}

impl ArchiveRecoveryContract {
    pub const fn version(self) -> i64 {
        match self {
            Self::InternalRenameV2 => 2,
        }
    }
}

/// Classification of the durable archive recovery facts used at startup.
/// Retired V1 and unknown versions are preserved as data so callers can fail
/// closed without accidentally treating them as legacy jobs or replaying V1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveRecoveryDispatch {
    Legacy,
    RetiredV1,
    InternalRenameV2,
    Unknown(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveRecoveryPhase {
    Prepared,
    Committed,
}

/// Outcome of the atomic cancellation decision taken against the durable
/// archive commit boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveCancellationDecision {
    /// The job was transitioned to `CANCELLED` with its state-change event in
    /// the same transaction.
    Cancelled,
    /// A PREPARED/COMMITTED journal owns the job: the archive commit wins and
    /// no cancellation state was written.
    CommitWins,
    /// The job was already terminal; nothing was written.
    AlreadyDecided,
}

impl ArchiveRecoveryPhase {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Prepared => "PREPARED",
            Self::Committed => "COMMITTED",
        }
    }
}

// Recovery database capability is split by complete operation. The public
// `Database` methods and the module path are unchanged.
mod dispatch;
mod finalization;
mod v2_journal;

impl Database {
    pub fn declared_recovery_contract_job_ids(&self) -> Result<Vec<String>, StorageError> {
        let mut statement = self.connection.prepare(
            "SELECT id FROM jobs WHERE recovery_contract_version IS NOT NULL ORDER BY updated_at, id",
        )?;
        Ok(statement
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveRecoveryManifestV2Record {
    pub job_id: String,
    pub attempt_count: u32,
    pub tweet_row_id: i64,
    pub archive_directory: String,
    pub manifest_json: String,
    pub manifest_sha256: String,
    /// Authoritative mutable rename progress tracked in the
    /// `archive_recovery_v2.rename_progress` column. The JSON manifest is the
    /// immutable plan: its embedded `rename_phase` is always `PLANNED` and is
    /// never rewritten by phase transitions.
    pub rename_progress: String,
    pub phase: ArchiveRecoveryPhase,
    pub created_at: String,
    pub updated_at: String,
}

impl Database {
    /// Select recovery or normal resume from durable internal facts and the
    /// declared contract. Retired V1 contracts and residual V1 journal rows
    /// are classified as `RetiredV1` so callers fail closed without replaying
    /// or silently re-running them.
    pub fn startup_recovery_dispatch(
        &self,
        job_id: &str,
    ) -> Result<ArchiveRecoveryDispatch, StorageError> {
        let contract = self.archive_recovery_contract(job_id)?;
        match contract {
            Some(1) => Ok(ArchiveRecoveryDispatch::RetiredV1),
            Some(2) => {
                let has_v1 = self.has_v1_recovery_journal(job_id)?;
                let has_v2 = self.v2_journal_state(job_id)?;
                if has_v2.is_some() && !has_v1 {
                    Ok(ArchiveRecoveryDispatch::InternalRenameV2)
                } else {
                    Err(StorageError::InvalidMetadata(
                        "declared InternalRenameV2 archive recovery journal is missing".into(),
                    ))
                }
            }
            Some(version) => Ok(ArchiveRecoveryDispatch::Unknown(version)),
            None => {
                if self.v2_journal_state(job_id)?.is_some() {
                    return Err(StorageError::InvalidMetadata(
                        "archive recovery journal exists without a declared contract".into(),
                    ));
                }
                if self.has_v1_recovery_journal(job_id)? {
                    return Ok(ArchiveRecoveryDispatch::RetiredV1);
                }
                Ok(ArchiveRecoveryDispatch::Legacy)
            }
        }
    }
}

fn archive_recovery_v2_record_from_row(
    row: &rusqlite::Row<'_>,
) -> rusqlite::Result<ArchiveRecoveryManifestV2Record> {
    let rename_progress: String = row.get(6)?;
    let phase: String = row.get(7)?;
    let phase = match phase.as_str() {
        "PREPARED" | "COMMITTED" => match phase.as_str() {
            "COMMITTED" => ArchiveRecoveryPhase::Committed,
            _ => ArchiveRecoveryPhase::Prepared,
        },
        _ => return Err(rusqlite::Error::InvalidQuery),
    };
    Ok(ArchiveRecoveryManifestV2Record {
        job_id: row.get(0)?,
        attempt_count: row.get::<_, i64>(1)?.max(0) as u32,
        tweet_row_id: row.get(2)?,
        archive_directory: row.get(3)?,
        manifest_json: row.get(4)?,
        manifest_sha256: row.get(5)?,
        rename_progress,
        phase,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
    })
}
