use std::path::PathBuf;

use crate::ArchiveTweetRequest;
use crate::executor::{CancellationToken, JobExecutionError, JobExecutionResult, JobSnapshot};
use xarchive_sidecar_supervisor::SidecarSupervisor;
use xarchive_storage::{ArchiveService, BatchOutputSettings, FileStore};

use super::execution::ArchiveExecutionContext;

/// Move-only pending archive publication: owns the Storage half and carries all
/// facts needed to call the crash-safe
/// [`xarchive_storage::ArchiveService::publish_internal_v2_attempt`]. The
/// value is consumed by `finalize` so publication facts can never be replayed.
/// CROSS_PLATFORM_CHANGE_REQUIRED (ADR-015 clause 8): the runner receives the
/// same Storage/process owners without transferring a borrowed session.
pub struct PendingArchivePublication {
    pub(super) service: Box<xarchive_storage::ArchiveService>,
    attempt_identity: xarchive_workflow::AttemptIdentity,
    job_id: String,
    tweet_row_id: i64,
    expected_tweet_id: String,
    metadata: serde_json::Value,
    files: Vec<xarchive_protocol::DownloadFile>,
    final_directory: std::path::PathBuf,
    archived_at: String,
    output_settings: BatchOutputSettings,
    /// Frozen D1 selection for this attempt. `None` means the job predates v4
    /// settings and keeps the historical unconditional export behaviour.
    metadata_output: Option<crate::executor::MetadataOutputSettings>,
    files_copied: u32,
    download_metrics: Option<xarchive_storage::JobDownloadMetrics>,
    telegram: crate::config::TelegramConfig,
    pub(super) finalized: bool,
    pub(super) _sidecar_owner: SidecarSupervisor,
    _retained_aria2: Option<xarchive_download::Aria2Supervisor>,
}

impl PendingArchivePublication {
    /// Freeze verified attempt facts and transfer the exact execution-owned
    /// Storage and process handles into the runner's move-only pending value.
    #[allow(clippy::too_many_arguments, clippy::result_large_err)]
    pub(super) fn from_verified_facts(
        context: ArchiveExecutionContext,
        facts: AttemptArchiveFacts,
        request: &ArchiveTweetRequest,
        job: &JobSnapshot,
        output_settings: BatchOutputSettings,
        tweet_row_id: i64,
        archived_at: &str,
        metadata_output: Option<crate::executor::MetadataOutputSettings>,
    ) -> Result<Self, (ArchiveExecutionContext, JobExecutionError)> {
        let AttemptArchiveFacts {
            attempt_identity,
            metadata,
            files,
            staging_dir: _,
            transfer_file_count,
            download_metrics,
            #[cfg(any(target_os = "linux", windows))]
                retained_aria2: facts_retained_aria2,
        } = facts;
        #[cfg(any(target_os = "linux", windows))]
        if facts_retained_aria2.is_some() {
            return Err((
                context,
                JobExecutionError {
                    error_code: "ARCHIVE_WRITER_DRAIN_FAILED".to_owned(),
                    error_message: "retained aria2 owner is not drained".to_owned(),
                    persistence_already_updated: false,
                },
            ));
        }
        if job.job_id != attempt_identity.job_id()
            || job.tweet_id != request.tweet.tweet_id
            || attempt_identity.attempt() == 0
        {
            return Err((
                context,
                JobExecutionError {
                    error_code: "PUBLICATION_IDENTITY_MISMATCH".to_owned(),
                    error_message: "archive request does not match the claimed attempt".to_owned(),
                    persistence_already_updated: false,
                },
            ));
        }
        let telegram = context.completion_telegram_config();
        let (database, file_store, supervisor, _aria2_program, _use_aria2, retained_aria2) =
            context.into_parts();
        let service = Box::new(ArchiveService::new(database, file_store));
        let final_directory = PathBuf::from("Tweets").join(&request.tweet.tweet_id);
        Ok(Self {
            service,
            attempt_identity,
            job_id: job.job_id.clone(),
            tweet_row_id,
            expected_tweet_id: request.tweet.tweet_id.clone(),
            metadata,
            files,
            final_directory,
            archived_at: archived_at.to_owned(),
            output_settings,
            metadata_output,
            files_copied: transfer_file_count as u32,
            download_metrics,
            telegram,
            finalized: false,
            _sidecar_owner: supervisor,
            _retained_aria2: retained_aria2,
        })
    }

    /// Bridges the runner-owned execution to the crash-safe storage commit.
    ///
    /// Consumes the pending publication exactly once through the same Storage
    /// owner while the runner still holds the live session and writer owner.
    pub(crate) fn finalize<C: xarchive_workflow::coordination::Coordinator>(
        &mut self,
        session: &xarchive_workflow::ExecutionSession<'_, C>,
        publication_owner: &xarchive_workflow::PublicationOwner,
        cancellation: &CancellationToken,
    ) -> Result<JobExecutionResult, JobExecutionError> {
        if std::mem::replace(&mut self.finalized, true) {
            return Err(JobExecutionError {
                error_code: "PUBLICATION_ALREADY_FINALIZED".to_owned(),
                error_message: "pending publication may only be finalized once".to_owned(),
                persistence_already_updated: false,
            });
        }
        if cancellation.is_cancelled() {
            return Err(JobExecutionError {
                error_code: "TRANSFER_CANCELLED".to_owned(),
                error_message: "archive publication was cancelled before PREPARED".to_owned(),
                persistence_already_updated: false,
            });
        }
        if session.job_id() != self.job_id
            || session.attempt().job_id() != self.job_id
            || session.attempt() != &self.attempt_identity
            || session.destination()
                != self
                    .service
                    .files
                    .archive_path(&self.final_directory)
                    .map_err(|error| JobExecutionError {
                        error_code: "ARCHIVE_DESTINATION_INVALID".to_owned(),
                        error_message: error.to_string(),
                        persistence_already_updated: false,
                    })?
        {
            return Err(JobExecutionError {
                error_code: "PUBLICATION_IDENTITY_MISMATCH".to_owned(),
                error_message: "pending archive does not match the live session".to_owned(),
                persistence_already_updated: false,
            });
        }
        publication_owner
            .close_admission()
            .map_err(|error| JobExecutionError {
                error_code: "PUBLICATION_DRAIN_INCOMPLETE".to_owned(),
                error_message: format!("writer admission could not be closed: {error:?}"),
                persistence_already_updated: false,
            })?;
        let permit = match publication_owner.authorize(session) {
            Ok(permit) => permit,
            Err(error) => {
                return Err(match error {
                    xarchive_workflow::PublicationError::AttemptMismatch => JobExecutionError {
                        error_code: "PUBLICATION_ATTEMPT_MISMATCH".to_owned(),
                        error_message: "publication attempt mismatch".to_owned(),
                        persistence_already_updated: false,
                    },
                    xarchive_workflow::PublicationError::DestinationMismatch => JobExecutionError {
                        error_code: "PUBLICATION_DESTINATION_MISMATCH".to_owned(),
                        error_message: "publication destination mismatch".to_owned(),
                        persistence_already_updated: false,
                    },
                    xarchive_workflow::PublicationError::IncompleteDrain => JobExecutionError {
                        error_code: "PUBLICATION_INCOMPLETE_DRAIN".to_owned(),
                        error_message: "publication incomplete drain".to_owned(),
                        persistence_already_updated: false,
                    },
                    xarchive_workflow::PublicationError::SessionMismatch => JobExecutionError {
                        error_code: "PUBLICATION_SESSION_MISMATCH".to_owned(),
                        error_message: "publication session mismatch".to_owned(),
                        persistence_already_updated: false,
                    },
                    xarchive_workflow::PublicationError::AlreadyPublished => JobExecutionError {
                        error_code: "PUBLICATION_ALREADY_PUBLISHED".to_owned(),
                        error_message: "publication already published".to_owned(),
                        persistence_already_updated: false,
                    },
                    _ => JobExecutionError {
                        error_code: "PUBLICATION_AUTHORIZATION_REJECTED".to_owned(),
                        error_message: "publication authorization rejected".to_owned(),
                        persistence_already_updated: false,
                    },
                });
            }
        };
        let attempt_count = session.attempt().attempt();
        let preview = self
            .service
            .preview_sidecar_archive_attempt(
                &self.job_id,
                attempt_count,
                &self.expected_tweet_id,
                &self.metadata,
                &self.files,
                &self.archived_at,
                &self.output_settings,
            )
            .map_err(|error| JobExecutionError {
                error_code: "ARCHIVE_PREVIEW_FAILED".to_owned(),
                error_message: error.to_string(),
                persistence_already_updated: false,
            })?;
        let telegram_intent = if crate::telegram_send::auto_send_enabled(&self.telegram) {
            match self
                .service
                .database
                .active_telegram_credential_generation()
            {
                Ok(Some((_, bot, _))) => {
                    let normalized_directory = normalize_archive_directory(&self.final_directory);
                    let (resolved_tags, resolved_route) = self
                        .service
                        .database
                        .resolve_tags_and_route_for_archive_metadata(
                            self.tweet_row_id,
                            &preview.metadata,
                        )
                        .unwrap_or_default();
                    match crate::telegram_send::ArchiveSendIntent::from_archive_metadata_with_tags_and_route(
                        self.tweet_row_id,
                        normalized_directory,
                        &preview.metadata,
                        &resolved_tags,
                        resolved_route.as_ref(),
                        &self.telegram,
                        &bot,
                    ) {
                        Ok(intent) => {
                            match intent.to_journal_record(&self.job_id, &self.archived_at) {
                                Ok(record) => Some(record),
                                Err(error) => {
                                    eprintln!(
                                        "[xarchive-archive] job={} failed to serialize telegram send intent: {error}",
                                        self.job_id
                                    );
                                    None
                                }
                            }
                        }
                        Err(error) => {
                            eprintln!(
                                "[xarchive-archive] job={} failed to build telegram send intent: {error}",
                                self.job_id
                            );
                            None
                        }
                    }
                }
                Ok(None) => None,
                Err(error) => {
                    eprintln!(
                        "[xarchive-archive] job={} failed to read active telegram credential generation: {error}",
                        self.job_id
                    );
                    None
                }
            }
        } else {
            None
        };
        // D1: serialize the selected user-facing formats from the same canonical
        // DTO that the internal recovery manifest is built from. A serialization
        // failure here aborts before any file mutation or PREPARED journal, so a
        // half-written export can never be published.
        let metadata_exports = match self.metadata_output.as_ref() {
            None => None,
            Some(settings) => Some(settings.serialize_metadata(&preview.metadata).map_err(
                |error| JobExecutionError {
                    error_code: "ARCHIVE_METADATA_EXPORT_FAILED".to_owned(),
                    error_message: error,
                    persistence_already_updated: false,
                },
            )?),
        };
        let request = xarchive_storage::SidecarArchiveRequest {
            job_id: &self.job_id,
            tweet_row_id: self.tweet_row_id,
            expected_tweet_id: &self.expected_tweet_id,
            metadata: &self.metadata,
            files: &self.files,
            final_directory: &self.final_directory,
            archived_at: &self.archived_at,
            telegram_intent: telegram_intent.as_ref(),
            output_settings: &self.output_settings,
            metadata_exports: metadata_exports.as_deref(),
        };
        let archive_directory = self.final_directory.to_string_lossy().to_string();
        if let Some(intent) = &telegram_intent {
            self.service
                .database
                .prepare_telegram_archive_intent(intent)
                .map_err(|error| JobExecutionError {
                    error_code: "TELEGRAM_INTENT_PREPARE_FAILED".to_owned(),
                    error_message: error.to_string(),
                    persistence_already_updated: false,
                })?;
        }
        let contract = self
            .service
            .database
            .archive_recovery_contract(&self.job_id)
            .map_err(|error| JobExecutionError {
                error_code: "ARCHIVE_PUBLISH_FAILED".to_owned(),
                error_message: error.to_string(),
                persistence_already_updated: false,
            })?;
        let publish_result = if contract
            == Some(xarchive_storage::ArchiveRecoveryContract::InternalRenameV2.version())
        {
            self.service
                .publish_internal_v2_attempt(request, attempt_count, permit)
        } else {
            Err(xarchive_storage::StorageError::InvalidState(format!(
                "ARCHIVE_RECOVERY_V1_RETIRED: unsupported archive recovery contract {contract:?}"
            )))
        };
        publish_result
            .map(|_| {
                if let Some(mut metrics) = self.download_metrics.take() {
                    let finished_at = crate::clock::now_iso();
                    metrics.task_finished_at = Some(finished_at.clone());
                    let _ = self
                        .service
                        .database
                        .record_download_metrics(&metrics, &finished_at);
                }
                JobExecutionResult {
                    files_copied: self.files_copied,
                    archive_directory,
                    download_event_recorded: false,
                    state_already_updated: false,
                    pending_publication: None,
                }
            })
            .map_err(|error| JobExecutionError {
                error_code: "ARCHIVE_PUBLISH_FAILED".to_owned(),
                error_message: error.to_string(),
                persistence_already_updated: false,
            })
    }
}

impl std::fmt::Debug for PendingArchivePublication {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PendingArchivePublication")
            .field("attempt_identity", &self.attempt_identity)
            .field("job_id", &self.job_id)
            .field("tweet_row_id", &self.tweet_row_id)
            .field("expected_tweet_id", &self.expected_tweet_id)
            .field("metadata", &self.metadata)
            .field("files", &self.files)
            .field("final_directory", &self.final_directory)
            .field("archived_at", &self.archived_at)
            .field("output_settings", &self.output_settings)
            .field("files_copied", &self.files_copied)
            .field("telegram", &self.telegram)
            .field("finalized", &self.finalized)
            .field("finalized", &self.finalized)
            .finish()
    }
}

/// Attempt-owned archive facts produced before publication.
///
/// Unlike [`JobExecutionResult`], this type is deliberately non-`Clone` and
/// carries the durable attempt identity plus the drained process owners that
/// must stay alive across the archive/publication seam. Publication code
/// receives this value by move, so a stale result cannot be replayed for
/// another attempt and a drained owner cannot be dropped before the
/// runner-local finalization observes it.
///
/// The drain-gated constructor rejects facts unless the owned Sidecar has
/// shut down successfully before publication.
#[derive(Debug)]
pub(crate) struct AttemptArchiveFacts {
    pub(crate) attempt_identity: xarchive_workflow::AttemptIdentity,
    #[allow(dead_code)]
    pub(crate) metadata: serde_json::Value,
    pub(crate) files: Vec<xarchive_protocol::DownloadFile>,
    pub(crate) staging_dir: std::path::PathBuf,
    pub(crate) transfer_file_count: usize,
    pub(crate) download_metrics: Option<xarchive_storage::JobDownloadMetrics>,
    #[cfg(any(target_os = "linux", windows))]
    #[allow(dead_code)]
    pub(crate) retained_aria2: Option<xarchive_download::Aria2Supervisor>,
}

/// Drain-gated constructor probe: a facts value can only be built while the
/// caller still owns its Sidecar supervisor and has observed a successful
/// shutdown. Failure to drain refuses facts construction, so publication can
/// never proceed past an undrained writer.
impl AttemptArchiveFacts {
    #[allow(dead_code)]
    pub(crate) fn after_sidecar_drain(
        supervisor: &mut SidecarSupervisor,
        attempt_identity: xarchive_workflow::AttemptIdentity,
        metadata: serde_json::Value,
        files: Vec<xarchive_protocol::DownloadFile>,
        staging_dir: std::path::PathBuf,
        #[cfg(any(target_os = "linux", windows))] retained_aria2: Option<
            xarchive_download::Aria2Supervisor,
        >,
    ) -> Result<Self, xarchive_sidecar_supervisor::SupervisorError> {
        supervisor.shutdown()?;
        let transfer_file_count = files.len();
        Ok(Self {
            attempt_identity,
            metadata,
            files,
            staging_dir,
            transfer_file_count,
            download_metrics: None,
            #[cfg(any(target_os = "linux", windows))]
            retained_aria2,
        })
    }
}

/// Verify that a facts value still points at the immutable staging tree it was
/// built from. Publication must refuse when the attempt directory vanished,
/// became a non-directory, or was replaced by a symlink/reparse point after
/// the transfer completed; re-creating it here would turn a missing payload
/// into an apparently valid empty tree.
pub(super) fn verify_attempt_facts_staging(
    files: &FileStore,
    job_id: &str,
    facts: &AttemptArchiveFacts,
) -> Result<(), String> {
    // Resolve the live attempt tree from the durable identity carried by the
    // facts, never from a directory name that could be forged after transfer.
    let expected = files
        .existing_attempt_staging_dir(job_id, facts.attempt_identity.attempt())
        .map_err(|error| error.to_string())?;
    if expected != facts.staging_dir {
        return Err(
            "attempt facts staging path does not match immutable attempt staging".to_owned(),
        );
    }
    if facts.files.len() != facts.transfer_file_count {
        return Err("attempt facts file count does not match transfer-derived count".to_owned());
    }
    Ok(())
}

pub(super) fn normalize_archive_directory(path: &std::path::Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}
