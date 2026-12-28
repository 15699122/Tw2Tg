use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::ArchiveTweetRequest;
use crate::executor::{
    CancellationToken, JobExecution, JobExecutionError, JobExecutionResult, JobSnapshot,
};
use xarchive_sidecar_supervisor::SidecarSupervisor;
use xarchive_storage::{Database, FileStore};

use super::helpers::{merge_browser_relationships, sample_completion_config};
use super::publication::{
    AttemptArchiveFacts, PendingArchivePublication, verify_attempt_facts_staging,
};

type ArchiveExecutionFailure = (String, Option<xarchive_download::Aria2Supervisor>);

pub(crate) struct SidecarArchiveResult {
    pub(crate) metadata: serde_json::Value,
    pub(crate) files: Vec<xarchive_protocol::DownloadFile>,
    #[cfg(any(target_os = "linux", windows))]
    pub(crate) retained_aria2: Option<xarchive_download::Aria2Supervisor>,
}

pub(crate) struct SidecarDownloadRequest {
    pub(crate) job_id: String,
    pub(crate) request_id: String,
    pub(crate) url: String,
    pub(crate) staging_dir: PathBuf,
    pub(crate) browser: Option<String>,
    pub(crate) profile: Option<String>,
    /// The task's validated downloader-argument snapshot. The gallery-dl
    /// direct-download path forwards `gallery_dl`; the aria2 path forwards
    /// `aria2`. Both were validated by the Rust argument-policy authority when
    /// the task snapshot was accepted and are never resampled or rewritten.
    pub(crate) downloader_arguments: crate::executor::DownloaderArgumentSnapshot,
    pub(crate) gallery_dl_program: Option<String>,
}

/// Resources required by one archive execution.
///
/// The context is independent from Tauri State and is created by the
/// production executor factory from the persisted execution spec.
pub(crate) struct ArchiveExecutionContext {
    #[cfg(target_os = "linux")]
    pub(crate) containment: Option<crate::executor::AttemptWriterDomain>,
    #[cfg(windows)]
    pub(crate) containment: Option<crate::executor::WindowsAttemptWriterDomain>,
    pub(crate) attempt: Option<xarchive_workflow::AttemptIdentity>,
    pub(crate) publication_registration: Option<xarchive_workflow::WriterRegistration>,
    pub(crate) telegram_config_file: Option<PathBuf>,
    pub(crate) telegram: crate::config::TelegramConfig,
    pub(crate) database: Database,
    pub(crate) files: FileStore,
    pub(crate) supervisor: SidecarSupervisor,
    retained_aria2: Option<xarchive_download::Aria2Supervisor>,
    pub(crate) aria2_program: Option<String>,
    pub(crate) use_aria2: bool,
    pub(crate) network: crate::executor::ExecutorNetworkConfig,
    pub(crate) downloader_arguments: crate::executor::DownloaderArgumentSnapshot,
    pub(crate) gallery_dl_program: Option<String>,
}

/// Adapter that connects one State-independent archive resource bundle to the
/// executor's single-Job execution port.
pub(crate) struct ArchiveExecutionJob {
    context: Arc<Mutex<Option<ArchiveExecutionContext>>>,
    request: ArchiveTweetRequest,
    output_settings: xarchive_storage::BatchOutputSettings,
    metadata_output: Option<crate::executor::MetadataOutputSettings>,
    tweet_row_id: i64,
    request_id: String,
    archived_at: String,
}

impl ArchiveExecutionJob {
    pub(crate) fn with_metadata_output(
        mut self,
        settings: Option<crate::executor::MetadataOutputSettings>,
    ) -> Self {
        self.metadata_output = settings;
        self
    }
    // The production executor factory owns one resource context per Job.
    pub(crate) fn new(
        context: ArchiveExecutionContext,
        request: ArchiveTweetRequest,
        output_settings: xarchive_storage::BatchOutputSettings,
        tweet_row_id: i64,
        request_id: String,
        archived_at: String,
    ) -> (Self, Arc<Mutex<Option<ArchiveExecutionContext>>>) {
        let context = Arc::new(Mutex::new(Some(context)));
        (
            Self {
                context: context.clone(),
                request,
                output_settings,
                metadata_output: None,
                tweet_row_id,
                request_id,
                archived_at,
            },
            context,
        )
    }
}

impl JobExecution for ArchiveExecutionJob {
    fn execute(
        &mut self,
        job: &JobSnapshot,
        cancellation: &CancellationToken,
    ) -> Result<JobExecutionResult, JobExecutionError> {
        if job.tweet_id != self.request.tweet.tweet_id {
            return Err(JobExecutionError {
                error_code: "JOB_IDENTITY_MISMATCH".to_owned(),
                error_message: "executor Job tweet identity does not match archive request"
                    .to_owned(),
                persistence_already_updated: false,
            });
        }
        let context = self
            .context
            .lock()
            .map_err(|_| JobExecutionError {
                error_code: "EXECUTION_CONTEXT_POISONED".to_owned(),
                error_message: "archive execution context lock was poisoned".to_owned(),
                persistence_already_updated: false,
            })?
            .take()
            .ok_or_else(|| JobExecutionError {
                error_code: "EXECUTION_ALREADY_CONSUMED".to_owned(),
                error_message: "archive execution context was already consumed".to_owned(),
                persistence_already_updated: false,
            })?;
        match execute_archive_context(
            context,
            &self.request,
            &self.output_settings,
            self.metadata_output.as_ref(),
            job,
            self.tweet_row_id,
            &self.request_id,
            &self.archived_at,
            cancellation,
        ) {
            Ok((context, result)) => {
                if let Some(context) = context
                    && let Ok(mut stored) = self.context.lock()
                {
                    *stored = Some(context);
                }
                Ok(result)
            }
            Err(payload) => {
                let (context, error) = *payload;
                if let Ok(mut stored) = self.context.lock() {
                    *stored = Some(context);
                }
                Err(error)
            }
        }
    }
}

/// Run one archive execution against an already-built context.
///
/// The argument count is above clippy's threshold because every value is a
/// distinct input to the execution contract; bundling them into a struct would
/// be a shared-signature change that needs its own reviewed batch, so the lint
/// is scoped here instead of refactored as a drive-by.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn execute_archive_context(
    mut context: ArchiveExecutionContext,
    request: &ArchiveTweetRequest,
    _output_settings: &xarchive_storage::BatchOutputSettings,
    metadata_output: Option<&crate::executor::MetadataOutputSettings>,
    job: &JobSnapshot,
    _tweet_row_id: i64,
    request_id: &str,
    archived_at: &str,
    cancellation: &CancellationToken,
) -> Result<
    (Option<ArchiveExecutionContext>, JobExecutionResult),
    Box<(ArchiveExecutionContext, JobExecutionError)>,
> {
    let Some(_attempt_identity) = context
        .attempt
        .as_ref()
        .filter(|identity| identity.job_id() == job.job_id)
        .cloned()
    else {
        return Err(Box::new((
            context,
            JobExecutionError {
                error_code: "ATTEMPT_EXECUTION_REQUIRED".to_owned(),
                error_message: "archive execution requires a matching claimed attempt identity"
                    .to_owned(),
                persistence_already_updated: false,
            },
        )));
    };
    let facts = match collect_attempt_facts(
        &mut context,
        request,
        job,
        request_id,
        archived_at,
        cancellation,
    ) {
        Ok(facts) => facts,
        Err((error_code, error_message)) => {
            // `collect_attempt_facts` already performed the Sidecar drain
            // gate; its error preserves the drain diagnostic. The legacy
            // error return below keeps the context recoverable for the
            // existing caller contract.
            return Err(Box::new((
                context,
                JobExecutionError {
                    error_code,
                    error_message,
                    persistence_already_updated: false,
                },
            )));
        }
    };
    let pending = match PendingArchivePublication::from_verified_facts(
        context,
        facts,
        request,
        job,
        _output_settings.clone(),
        _tweet_row_id,
        archived_at,
        metadata_output.cloned(),
    ) {
        Ok(pending) => pending,
        Err((context, error)) => return Err(Box::new((context, error))),
    };
    Ok((
        None,
        JobExecutionResult {
            files_copied: 0,
            archive_directory: PathBuf::from("Tweets")
                .join(&request.tweet.tweet_id)
                .to_string_lossy()
                .to_string(),
            download_event_recorded: false,
            state_already_updated: false,
            pending_publication: Some(Box::new(pending)),
        },
    ))
}

/// Collect verified attempt facts without publishing.
///
/// This separates the archive half of `execute_archive_context` from the
/// legacy publication half: it runs the existing download, performs the
/// existing Sidecar drain gate, verifies the immutable attempt staging tree,
/// and returns the move-only facts value. The legacy publication path stays
/// in `execute_archive_context` until the runner-local fenced
/// prepare/publish/finalize composition lands; production scheduling,
/// recovery, and v2 remain fail-closed.
#[allow(clippy::too_many_arguments)]
pub(super) fn collect_attempt_facts(
    context: &mut ArchiveExecutionContext,
    request: &ArchiveTweetRequest,
    job: &JobSnapshot,
    request_id: &str,
    archived_at: &str,
    cancellation: &CancellationToken,
) -> Result<AttemptArchiveFacts, (String, String)> {
    // Recover the durable attempt identity established by the claim before any
    // writer starts. Facts are bound to this identity, not derived from a
    // directory name after the fact.
    let attempt_identity = context
        .attempt
        .as_ref()
        .filter(|identity| identity.job_id() == job.job_id && identity.attempt() > 0)
        .cloned()
        .ok_or_else(|| {
            (
                "ATTEMPT_EXECUTION_REQUIRED".to_owned(),
                "attempt-owned archive execution is required".to_owned(),
            )
        })?;

    // Create the attempt-scoped staging tree exactly once, after the claim.
    let attempt_staging = context
        .create_attempt_staging_directory(&job.job_id)
        .map_err(|message| ("ATTEMPT_STAGING_REQUIRED".to_owned(), message))?;

    let download_started_at = crate::clock::now_iso();
    let download_timer = std::time::Instant::now();
    let backend = if context.use_aria2 {
        "aria2".to_owned()
    } else {
        "gallery-dl".to_owned()
    };
    let attempt_count = attempt_identity.attempt();

    let mut result = match context.download_v2(
        request,
        &job.job_id,
        &attempt_staging,
        request_id,
        archived_at,
        cancellation,
    ) {
        Ok(result) => result,
        // Preserve any undrained aria2 owner in the context so the caller can
        // observe and clean it up instead of silently dropping it.
        Err((message, retained_aria2)) => {
            let failed_at = crate::clock::now_iso();
            let failed_metrics = xarchive_storage::JobDownloadMetrics {
                job_id: job.job_id.clone(),
                backend: Some(backend),
                download_started_at: Some(download_started_at),
                download_finished_at: None,
                task_finished_at: Some(failed_at.clone()),
                downloaded_bytes: None,
                download_duration_ms: Some(
                    download_timer.elapsed().as_millis().min(u64::MAX as u128) as u64,
                ),
                attempt_count,
            };
            let _ = context
                .database
                .record_download_metrics(&failed_metrics, &failed_at);
            context.retained_aria2 = retained_aria2;
            let (error_code, error_message) = match context.shutdown_sidecar() {
                Ok(()) => ("ARCHIVE_DOWNLOAD_FAILED".to_owned(), message),
                Err(shutdown) => (
                    "ARCHIVE_WRITER_DRAIN_FAILED".to_owned(),
                    format!("{message}; Sidecar shutdown incomplete: {shutdown}"),
                ),
            };
            return Err((error_code, error_message));
        }
    };
    let download_finished_at = crate::clock::now_iso();
    let download_duration_ms = download_timer.elapsed().as_millis().min(u64::MAX as u128) as u64;
    let downloaded_bytes = result
        .files
        .iter()
        .map(|file| file.size_bytes)
        .fold(0u64, u64::saturating_add);
    let download_metrics = xarchive_storage::JobDownloadMetrics {
        job_id: job.job_id.clone(),
        backend: Some(backend),
        download_started_at: Some(download_started_at),
        download_finished_at: Some(download_finished_at),
        task_finished_at: None,
        downloaded_bytes: Some(downloaded_bytes),
        download_duration_ms: Some(download_duration_ms),
        attempt_count,
    };

    #[cfg(any(target_os = "linux", windows))]
    let retained_aria2 = result.retained_aria2.take();
    if let Err(error) = context.shutdown_sidecar() {
        #[cfg(any(target_os = "linux", windows))]
        {
            // Preserve the transfer-retained owner before reporting the drain
            // failure so the caller is not left without cleanup authority. The
            // owner must be stored back unconditionally: a `Some` retained
            // supervisor is an undrained writer and must not be dropped.
            context.retained_aria2 = retained_aria2;
        }
        return Err((
            "ARCHIVE_WRITER_DRAIN_FAILED".to_owned(),
            format!("Sidecar shutdown incomplete: {error}"),
        ));
    }

    // A retained aria2 owner must already be drained before facts exist.
    // `run_transfer_with_supervisor` retains the supervisor exactly when its
    // shutdown reports failure, so any `Some` here is an undrained writer and
    // must refuse facts construction rather than flow into publication.
    #[cfg(any(target_os = "linux", windows))]
    if retained_aria2.is_some() {
        return Err((
            "ARCHIVE_WRITER_DRAIN_FAILED".to_owned(),
            "retained aria2 owner is not drained".to_owned(),
        ));
    }

    merge_browser_relationships(&mut result.metadata, &request.tweet);
    let facts = AttemptArchiveFacts {
        attempt_identity,
        metadata: result.metadata,
        files: result.files,
        staging_dir: attempt_staging,
        transfer_file_count: 0,
        download_metrics: Some(download_metrics),
        #[cfg(any(target_os = "linux", windows))]
        retained_aria2: None,
    };
    let facts = AttemptArchiveFacts {
        transfer_file_count: facts.files.len(),
        ..facts
    };
    verify_attempt_facts_staging(&context.files, &job.job_id, &facts)
        .map_err(|message| ("ATTEMPT_STAGING_UNVERIFIED".to_owned(), message))?;
    Ok(facts)
}

impl ArchiveExecutionContext {
    /// Stop the per-execution Sidecar and join its owned output readers before
    /// any archive metadata or completion writes. This proves local supervisor
    /// cleanup only; escaped descendants and crash recovery remain separate
    /// containment gates.
    pub(super) fn shutdown_sidecar(
        &mut self,
    ) -> Result<(), xarchive_sidecar_supervisor::SupervisorError> {
        self.supervisor.shutdown()
    }

    pub(super) fn completion_telegram_config(&self) -> crate::config::TelegramConfig {
        sample_completion_config(self.telegram_config_file.as_deref(), &self.telegram)
    }

    pub(crate) fn with_aria2_and_network(
        database: Database,
        files: FileStore,
        supervisor: SidecarSupervisor,
        aria2_program: Option<String>,
        use_aria2: bool,
        network: crate::executor::ExecutorNetworkConfig,
    ) -> Self {
        Self {
            attempt: None,
            publication_registration: None,
            #[cfg(any(target_os = "linux", windows))]
            containment: None,
            telegram_config_file: None,
            telegram: crate::config::TelegramConfig::default(),
            database,
            files,
            supervisor,
            retained_aria2: None,
            aria2_program,
            use_aria2,
            network,
            downloader_arguments: crate::executor::DownloaderArgumentSnapshot::historical(),
            gallery_dl_program: None,
        }
    }

    pub(crate) fn with_gallery_dl_program(mut self, program: Option<String>) -> Self {
        self.gallery_dl_program = program;
        self
    }

    pub(crate) fn with_attempt_identity(
        mut self,
        identity: xarchive_workflow::AttemptIdentity,
    ) -> Self {
        self.attempt = Some(identity);
        self
    }

    /// Attach the task's validated downloader-argument snapshot. Set by the
    /// production factory when it creates the context from the decoded spec, so
    /// the gallery-dl and aria2 paths forward exactly the arguments that were
    /// accepted for this task.
    pub(crate) fn with_downloader_arguments(
        mut self,
        downloader_arguments: crate::executor::DownloaderArgumentSnapshot,
    ) -> Self {
        self.downloader_arguments = downloader_arguments;
        self
    }

    pub(crate) fn into_parts(
        self,
    ) -> (
        Database,
        FileStore,
        SidecarSupervisor,
        Option<String>,
        bool,
        Option<xarchive_download::Aria2Supervisor>,
    ) {
        (
            self.database,
            self.files,
            self.supervisor,
            self.aria2_program,
            self.use_aria2,
            self.retained_aria2,
        )
    }

    #[allow(clippy::result_large_err)]
    pub(crate) fn download_v2(
        &mut self,
        request: &ArchiveTweetRequest,
        job_id: &str,
        staging_dir: &std::path::Path,
        request_id: &str,
        _now: &str,
        cancellation: &CancellationToken,
    ) -> Result<SidecarArchiveResult, ArchiveExecutionFailure> {
        let sidecar_request = SidecarDownloadRequest {
            job_id: job_id.to_owned(),
            request_id: request_id.to_owned(),
            url: request.tweet.url.clone(),
            staging_dir: staging_dir.to_path_buf(),
            browser: request.browser.clone(),
            profile: request.profile.clone(),
            downloader_arguments: self.downloader_arguments.clone(),
            gallery_dl_program: self.gallery_dl_program.clone(),
        };
        crate::production::execute_v2_archive(
            &mut self.supervisor,
            &sidecar_request,
            cancellation,
            self.aria2_program.as_deref(),
            self.use_aria2,
            &self.network,
            #[cfg(any(target_os = "linux", windows))]
            self.containment.as_ref(),
        )
    }

    /// Create attempt staging once, after the durable attempt claim.
    pub(super) fn create_attempt_staging_directory(&self, job_id: &str) -> Result<PathBuf, String> {
        let identity = self
            .attempt
            .as_ref()
            .filter(|identity| identity.job_id() == job_id && identity.attempt() > 0)
            .ok_or_else(|| "attempt-owned archive execution is required".to_owned())?;
        self.files
            .create_attempt_staging_dir(job_id, identity.attempt())
            .map_err(|error| error.to_string())
    }
}
