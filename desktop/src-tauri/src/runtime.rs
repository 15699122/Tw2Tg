use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex as StdMutex};
use std::time::{SystemTime, UNIX_EPOCH};

use xarchive_sidecar_supervisor::SidecarSupervisor;
use xarchive_storage::Database;

use crate::config::AppConfig;
use crate::executor::{CancellationToken, ExecutorRuntime};
use crate::logging::LogFile;
use crate::portable::{PortablePaths, portable_root};
#[cfg(unix)]
use crate::transport::DesktopTransportServer;
use crate::websocket_transport::DesktopWebSocketServer;
#[cfg(windows)]
use crate::windows_transport::DesktopTransportServer;

pub struct RuntimeState {
    pub(crate) portable_root: PathBuf,
    pub(crate) cache_root: PathBuf,
    pub(crate) download_root: PathBuf,
    pub(crate) logs_root: PathBuf,
    pub(crate) download_setup_required: bool,
    pub(crate) config: AppConfig,
    pub(crate) log_file: Option<LogFile>,
    pub(crate) database: Option<Database>,
    pub(crate) database_ready: bool,
    pub(crate) database_error: Option<String>,
    pub(crate) executor: ExecutorRuntime,
    pub(crate) telegram_worker: Option<crate::telegram_worker::TelegramWorker>,
    pub(crate) telegram_secrets: Option<SharedTelegramSecrets>,
    pub(crate) telegram_sender_error: Option<String>,
    pub(crate) telegram_migration_busy: bool,
    pub(crate) telegram_batch_error: Arc<StdMutex<Option<String>>>,
    pub(crate) telegram_progress: Arc<StdMutex<HashMap<String, xarchive_telegram::UploadStage>>>,
    #[cfg(unix)]
    pub(crate) transport_server: Option<DesktopTransportServer>,
    #[cfg(windows)]
    pub(crate) transport_server: Option<DesktopTransportServer>,
    #[cfg(windows)]
    pub(crate) transport_error: Option<String>,
    pub(crate) websocket_server: Option<DesktopWebSocketServer>,
    pub(crate) websocket_error: Option<String>,
    pub(crate) sidecar: Option<SidecarSupervisor>,
    pub(crate) sidecar_error: Option<String>,
    pub(crate) batch_cancellations: Arc<StdMutex<HashMap<String, CancellationToken>>>,
    pub(crate) migration_notice: Option<crate::commands::migration::MigrationNotice>,
    pub(crate) last_migration_auto_save_ms: u128,
}

/// Shared platform adapter handle. The wrapper sanitizes native errors before
/// they can reach commands, logs or the sender. It never stores a token itself.
#[derive(Clone)]
pub(crate) struct SharedTelegramSecrets(
    Arc<StdMutex<Box<dyn xarchive_telegram::SecretStore + Send>>>,
);

impl xarchive_telegram::SecretStore for SharedTelegramSecrets {
    fn get(&self, key: &str) -> Result<Option<String>, xarchive_telegram::SecretStoreError> {
        self.0
            .lock()
            .map_err(|_| secret_unavailable())?
            .get(key)
            .map_err(|_| secret_unavailable())
    }
    fn set(&mut self, key: &str, value: &str) -> Result<(), xarchive_telegram::SecretStoreError> {
        self.0
            .lock()
            .map_err(|_| secret_unavailable())?
            .set(key, value)
            .map_err(|_| secret_unavailable())
    }
    fn delete(&mut self, key: &str) -> Result<(), xarchive_telegram::SecretStoreError> {
        self.0
            .lock()
            .map_err(|_| secret_unavailable())?
            .delete(key)
            .map_err(|_| secret_unavailable())
    }
}

fn secret_unavailable() -> xarchive_telegram::SecretStoreError {
    xarchive_telegram::SecretStoreError::Unavailable("platform credential access failed".into())
}

pub(crate) fn timestamp_marker() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis().to_string())
        .unwrap_or_else(|_| "0".to_owned())
}

impl RuntimeState {
    /// Windows Owner calls this with its native adapter during setup. Installing
    /// the adapter also starts enabled sending; no adapter means fail closed.
    #[allow(dead_code)]
    pub(crate) fn install_telegram_secrets(
        &mut self,
        store: Box<dyn xarchive_telegram::SecretStore + Send>,
    ) -> Result<(), String> {
        if !self.stop_telegram_worker(std::time::Duration::from_secs(2)) {
            return Err("telegram worker still stopping".into());
        }
        self.telegram_secrets = Some(SharedTelegramSecrets(Arc::new(StdMutex::new(store))));
        self.restart_telegram_sender()
    }

    pub(crate) fn telegram_proxy(&self) -> Result<Option<String>, String> {
        // A Local Bot API server is on loopback, so it never uses a proxy.
        if self.config.telegram.endpoint_mode == xarchive_telegram::EndpointMode::Local {
            return Ok(None);
        }
        let resolution = crate::proxy::resolve(
            self.config.network.proxy_mode,
            self.config.network.normalized_proxy(),
            crate::proxy::platform_resolver().as_ref(),
            &self.config.telegram.api_base,
        );
        // Telegram is a side-effecting transport, so it takes the first candidate
        // and never walks the fallback list: retrying through another proxy after
        // a send could duplicate the message.
        //
        // The candidate is read directly rather than through `to_decision`, which
        // would collapse SOCKS into a bare string and let it be re-normalized as
        // an HTTP proxy.
        let Some(candidate) = resolution.primary() else {
            return Err(format!(
                "telegram proxy resolution unavailable: {}",
                resolution.reason.clone().unwrap_or_else(|| format!(
                    "the {} policy returned no route",
                    resolution.source.as_str()
                ))
            ));
        };
        match crate::proxy::normalize_candidate(candidate) {
            // `Direct` is a legitimate policy answer and means "no proxy".
            None => Ok(None),
            Some(endpoint) if endpoint.is_empty() => {
                Err("telegram proxy resolution returned an empty endpoint".to_owned())
            }
            Some(endpoint) => Ok(Some(endpoint)),
        }
    }

    pub(crate) fn restart_telegram_sender(&mut self) -> Result<(), String> {
        let result = (|| {
            if !self.stop_telegram_worker(std::time::Duration::from_secs(2)) {
                return Err("telegram worker still stopping".into());
            }
            if self.config.telegram.migration_pending {
                return Err("endpoint migration pending; sender remains paused".into());
            }
            if !self.config.telegram.enabled {
                return Ok(());
            }
            let secrets = self
                .telegram_secrets
                .clone()
                .ok_or("platform credential provider unavailable")?;
            let error_state = self.telegram_batch_error.clone();
            self.start_telegram_sender(secrets, self.telegram_proxy()?, move |result| {
                if let Ok(mut error) = error_state.lock() {
                    *error = result
                        .err()
                        .map(|_| "telegram batch failed; durable state retained".into());
                }
            })
        })();
        self.telegram_sender_error = result.as_ref().err().cloned();
        result
    }

    pub(crate) fn delete_telegram_secret(&mut self) -> Result<(), String> {
        use xarchive_telegram::SecretStore;
        if !self.stop_telegram_worker(std::time::Duration::from_secs(2)) {
            return Err("telegram worker still stopping".into());
        }
        let mut store = self
            .telegram_secrets
            .clone()
            .ok_or("platform credential provider unavailable")?;
        let database = self.database.as_ref().ok_or("database unavailable")?;
        if let Some((generation, _, reference)) = database
            .active_telegram_credential_generation()
            .map_err(|_| "credential state unavailable")?
        {
            database
                .retire_telegram_credential_generation(generation)
                .map_err(|_| "credential revocation failed")?;
            store
                .delete(&reference)
                .map_err(|_| "inactive credential cleanup failed")?;
        }
        Ok(())
    }
    /// Platform entry point: inject credentials, never synthesize a fallback.
    #[allow(dead_code)] // Windows Owner supplies the production adapter.
    pub(crate) fn start_telegram_sender<S, E>(
        &mut self,
        secrets: S,
        cloud_proxy: Option<String>,
        report: E,
    ) -> Result<(), String>
    where
        S: xarchive_telegram::SecretStore + Send + 'static,
        E: FnMut(Result<crate::telegram_send::SendRunSummary, String>) + Send + 'static,
    {
        if !self.stop_telegram_worker(std::time::Duration::from_secs(2)) {
            return Err("telegram worker still stopping".into());
        }
        if !self.config.telegram.enabled {
            return Ok(());
        }
        if !self.database_ready || self.download_setup_required {
            return Err("telegram runtime prerequisites unavailable".into());
        }
        self.telegram_worker = Some(crate::telegram_worker::TelegramWorker::start_sender(
            std::time::Duration::from_secs(5),
            self.executor.database_path().to_owned(),
            self.download_root.clone(),
            self.config.telegram.clone(),
            cloud_proxy,
            secrets,
            {
                self.telegram_progress
                    .lock()
                    .map_err(|_| "progress unavailable")?
                    .clear();
                self.telegram_progress.clone()
            },
            report,
        )?);
        Ok(())
    }

    /// Attach an injected sender only after its dependencies are available.
    /// Never replace a worker which still has an in-flight batch.
    #[allow(dead_code)] // Production caller awaits credential-provider injection.
    pub(crate) fn install_telegram_worker<F>(
        &mut self,
        interval: std::time::Duration,
        batch: F,
    ) -> Result<(), String>
    where
        F: FnMut(&crate::telegram_worker::WorkerStopSignal) + Send + 'static,
    {
        if !self.stop_telegram_worker(std::time::Duration::from_secs(2)) {
            return Err("telegram worker still stopping".into());
        }
        self.telegram_worker = Some(
            crate::telegram_worker::TelegramWorker::start_cooperative(interval, batch)
                .map_err(|_| "telegram worker start failed".to_owned())?,
        );
        Ok(())
    }

    pub(crate) fn stop_telegram_worker(&mut self, timeout: std::time::Duration) -> bool {
        if let Some(worker) = self.telegram_worker.as_mut()
            && !worker.stop_and_wait(timeout)
        {
            return false;
        }
        self.telegram_worker = None;
        true
    }

    /// Write one diagnostic line through the configured redaction boundary.
    ///
    /// Every module logs through this helper so the level filter, the secret
    /// redaction, and the rotation/size caps apply uniformly. A pre-release
    /// therefore reports detail across modules, while a stable release filters
    /// `Debug` lines and keeps progress, warnings, and errors.
    pub(crate) fn record(&self, level: crate::config::LogLevel, module: &str, message: &str) {
        let Some(log) = self.log_file.as_ref() else {
            return;
        };
        let _ = log.append(level, &format!("{module}: {message}"));
    }

    /// Record a `Debug` diagnostic line for `module`.
    pub(crate) fn debug(&self, module: &str, message: &str) {
        self.record(crate::config::LogLevel::Debug, module, message);
    }

    /// Record a `Warning` diagnostic line for `module`.
    pub(crate) fn warn(&self, module: &str, message: &str) {
        self.record(crate::config::LogLevel::Warning, module, message);
    }

    fn recover_executor_startup(&self) -> Result<(), String> {
        let recovery = self
            .executor
            .recover_startup()
            .map_err(|error| error.to_string())?;
        let results = recovery
            .join()
            .map_err(|_| "startup recovery worker failed".to_owned())?;
        self.record_startup_recovery_report(results)?;
        Ok(())
    }

    pub(crate) fn record_startup_recovery_report(
        &self,
        report: crate::executor::StartupRecoveryReport,
    ) -> Result<(), String> {
        if let Some(error) = report.fatal_error {
            self.warn(
                "executor",
                "startup recovery enumeration unavailable; no jobs dispatched",
            );
            return Err(error);
        }
        for outcome in report.outcomes {
            match outcome.status {
                crate::executor::StartupRecoveryStatus::Recovered => {
                    self.debug(
                        "executor",
                        &format!("recovery verified job={}", outcome.job_id),
                    );
                }
                crate::executor::StartupRecoveryStatus::DeferredByContention => self.warn(
                    "executor",
                    &format!(
                        "recovery deferred by contention job={}; retry on next startup",
                        outcome.job_id
                    ),
                ),
                crate::executor::StartupRecoveryStatus::Refused => self.warn(
                    "executor",
                    &format!(
                        "recovery refused job={}; durable attempt retained for retry/review",
                        outcome.job_id
                    ),
                ),
            }
        }
        Ok(())
    }

    /// Emit the startup recovery outcome lines from already-classified results.
    ///
    /// The production path reports through [`Self::record_startup_recovery_report`];
    /// this legacy tuple form is kept for the runtime regression tests that pin
    /// the exact log wording and the "no raw error detail" contract.
    #[cfg(test)]
    fn record_recovery_results(&self, results: Vec<(String, Result<bool, String>)>) {
        for (job, result) in results {
            match result {
                Ok(true) => self.debug("executor", &format!("recovery verified job={job}")),
                Ok(false) => self.warn(
                    "executor",
                    &format!("recovery deferred by contention job={job}; retry on next startup"),
                ),
                Err(_) => self.warn(
                    "executor",
                    &format!(
                        "recovery refused job={job}; durable attempt retained for retry/review"
                    ),
                ),
            }
        }
    }

    /// Record an `Error` diagnostic line for `module`.
    pub(crate) fn error(&self, module: &str, message: &str) {
        self.record(crate::config::LogLevel::Error, module, message);
    }

    fn start_transport(&mut self) -> Result<(), String> {
        let output_settings = match self.database.as_ref() {
            Some(database) => match database.get_setting("download.output_settings") {
                Ok(Some(value)) => serde_json::from_str(&value)
                    .map_err(|error| format!("invalid persisted output settings: {error}"))?,
                Ok(None) => xarchive_storage::BatchOutputSettings::default(),
                Err(error) => return Err(format!("failed to read output settings: {error}")),
            },
            None => xarchive_storage::BatchOutputSettings::default(),
        };
        let downloader_settings_raw = self
            .database
            .as_ref()
            .map(|database| database.get_setting("download.downloader_arguments"))
            .transpose()
            .map_err(|error| format!("failed to read downloader settings: {error}"))?
            .flatten();
        let downloader_settings = match downloader_settings_raw {
            Some(raw) => serde_json::from_str::<
                crate::commands::settings::DownloaderSettingsForTransport,
            >(&raw)
            .map_err(|error| format!("invalid persisted downloader settings: {error}"))?,
            None => crate::commands::settings::DownloaderSettingsForTransport {
                gallery_dl_json: "[]".to_owned(),
                aria2_json: "[]".to_owned(),
            },
        };
        let has_selected_arguments =
            !serde_json::from_str::<Vec<String>>(&downloader_settings.aria2_json)
                .map_err(|_| "aria2 arguments must be a JSON string array")?
                .is_empty();
        let tool_compatibility = if has_selected_arguments {
            Some(resolve_browser_tool_compatibility(
                self.executor.aria2_program(),
                self.executor.gallery_dl_program(),
                true,
            )?)
        } else {
            None
        };
        self.websocket_error = None;
        match DesktopWebSocketServer::start(
            self.executor.service(),
            self.executor.database_path().to_owned(),
            output_settings.clone(),
            true,
            tool_compatibility.clone().unwrap_or_default(),
        ) {
            Ok(server) => {
                let service = self.executor.service();
                let database_path = self.executor.database_path().to_owned();
                let download_root = self.download_root.clone();
                let staging_root = self.cache_root.join("staging");
                let cancellations = self.batch_cancellations.clone();
                let paths = crate::portable::PortablePaths::from_root(self.portable_root.clone());
                let worker_program =
                    crate::portable::resolve_config_path(&paths.root, &self.config.sidecar.worker);
                let sidecar_args = sidecar_runtime_args(&paths.root, &self.config);
                let sidecar_env = self.config.network.sidecar_env();
                let sidecar_env_remove = self.config.network.sidecar_env_remove();
                let discovery_timeout = std::time::Duration::from_secs(
                    self.config.network.discovery_timeout_seconds.max(1),
                );
                server
                    .session
                    .install_batch_completion_handler(std::sync::Arc::new(
                        move |batch_id, fallback_to_sidecar| {
                            let Ok(files) = xarchive_storage::FileStore::with_staging_root(
                                download_root.clone(),
                                staging_root.clone(),
                            ) else {
                                return;
                            };
                            if fallback_to_sidecar {
                                if worker_program.is_file() {
                                    let _ = crate::batch::spawn_account_batch(
                                        service.clone(),
                                        database_path.clone(),
                                        files,
                                        batch_id.to_owned(),
                                        worker_program.display().to_string(),
                                        sidecar_args.clone(),
                                        sidecar_env.clone(),
                                        sidecar_env_remove.clone(),
                                        discovery_timeout,
                                        crate::executor::CancellationToken::new(),
                                        cancellations.clone(),
                                    );
                                }
                            } else {
                                let _ = crate::batch::spawn_batch_dispatch(
                                    service.clone(),
                                    database_path.clone(),
                                    files,
                                    batch_id.to_owned(),
                                    cancellations.clone(),
                                );
                            }
                        },
                    ));
                let chunk_service = self.executor.service();
                let chunk_db_path = self.executor.database_path().to_owned();
                let chunk_download_root = self.download_root.clone();
                let chunk_staging_root = self.cache_root.join("staging");
                let chunk_cancellations = self.batch_cancellations.clone();
                server
                    .session
                    .install_batch_chunk_handler(std::sync::Arc::new(move |batch_id| {
                        let Ok(files) = xarchive_storage::FileStore::with_staging_root(
                            chunk_download_root.clone(),
                            chunk_staging_root.clone(),
                        ) else {
                            return;
                        };
                        let _ = crate::batch::spawn_batch_dispatch(
                            chunk_service.clone(),
                            chunk_db_path.clone(),
                            files,
                            batch_id.to_owned(),
                            chunk_cancellations.clone(),
                        );
                    }));
                self.websocket_server = Some(server);
            }
            Err(error) => self.websocket_error = Some(error),
        }
        #[cfg(unix)]
        {
            let endpoint = crate::transport::transport_endpoint(&self.portable_root);
            self.transport_server = Some(
                crate::transport::DesktopTransportServer::start_with_pairing(
                    self.executor.service(),
                    self.executor.database_path().to_owned(),
                    endpoint,
                    self.websocket_server
                        .as_ref()
                        .map(|server| server.pairing()),
                    output_settings.clone(),
                    true,
                    tool_compatibility.clone().unwrap_or_default(),
                )?,
            );
        }
        #[cfg(windows)]
        {
            self.transport_error = None;
            let endpoint = crate::windows_transport::transport_endpoint();
            self.transport_server = Some(
                crate::windows_transport::DesktopTransportServer::start_with_pairing(
                    self.executor.service(),
                    self.executor.database_path().to_owned(),
                    endpoint,
                    self.websocket_server
                        .as_ref()
                        .map(|server| server.pairing()),
                    output_settings,
                    true,
                    tool_compatibility.unwrap_or_default(),
                )?,
            );
        }
        Ok(())
    }

    fn stop_transport(&mut self) {
        self.transport_server.take();
        self.websocket_server.take();
    }

    /// Materialize captured archived plans without granting sending authority.
    /// A malformed intent is isolated and remains available for later review.
    fn reconcile_telegram_plans(&self) {
        let Some(database) = self.database.as_ref().filter(|_| self.database_ready) else {
            return;
        };
        match crate::telegram_send::reconcile_archived_send_intents(
            database,
            &crate::clock::now_iso(),
        ) {
            Ok(results) => {
                for (tweet_id, result) in results {
                    match result {
                        Ok(ids) => self.debug(
                            "telegram",
                            &format!("archive intent {tweet_id}: queued {} units", ids.len()),
                        ),
                        Err(_) => self.warn(
                            "telegram",
                            &format!(
                                "archive intent {tweet_id}: planning failed; retained for review"
                            ),
                        ),
                    }
                }
            }
            Err(_) => self.warn("telegram", "archive intent reconciliation unavailable"),
        }
    }

    /// Recover journaled file commits before executor startup examines jobs.
    /// Use a separate connection; never replace the runtime's database handle.
    fn recover_telegram_archives(&self) {
        if !self.database_ready {
            return;
        }
        let config = self.executor.config();
        let recovery = (|| -> Result<(), xarchive_storage::StorageError> {
            let database = Database::open(&config.database_path)?;
            let records = database.list_recoverable_telegram_archive_intents()?;
            if !records.iter().any(|record| record.state == "PREPARED") {
                return Ok(());
            }
            let files = xarchive_storage::FileStore::with_staging_root(
                config.archive_root.clone(),
                config.staging_root.clone(),
            )?;
            let mut service = xarchive_storage::ArchiveService::new(database, files);
            for record in records
                .into_iter()
                .filter(|record| record.state == "PREPARED")
            {
                if service
                    .recover_telegram_archive_intent(&record, &crate::clock::now_iso())
                    .is_err()
                {
                    self.warn(
                        "telegram",
                        &format!(
                            "archive intent {}: file recovery failed; retained for review",
                            record.tweet_row_id
                        ),
                    );
                }
            }
            Ok(())
        })();
        if recovery.is_err() {
            self.warn("telegram", "archive intent file recovery unavailable");
        }
    }

    /// Replace the executor while keeping every Browser transport entry point on
    /// the same service generation. A transport server captures an executor
    /// handle when it starts, so replacing only `RuntimeState.executor` would
    /// leave Native Host requests pointing at the closed generation.
    pub(crate) fn replace_executor(
        &mut self,
        config: crate::executor::ExecutorConfig,
    ) -> Result<(), String> {
        #[cfg(target_os = "linux")]
        let containment = self.executor.linux_containment();
        #[cfg(target_os = "linux")]
        if let Some(containment) = &containment {
            containment.validate_launch_paths()?;
        }
        if !self.stop_telegram_worker(std::time::Duration::from_secs(2)) {
            return Err("telegram worker still stopping".into());
        }
        self.stop_transport();
        self.executor
            .shutdown_in_place()
            .map_err(|error| error.to_string())?;
        self.executor = {
            #[cfg(target_os = "linux")]
            if let Some(containment) = containment {
                ExecutorRuntime::with_linux_containment(config, containment)
            } else {
                ExecutorRuntime::with_config(config)
            }
            #[cfg(not(target_os = "linux"))]
            ExecutorRuntime::with_config(config)
        };
        self.start_transport()?;
        self.recover_telegram_archives();
        self.recover_executor_startup()?;
        self.reconcile_telegram_plans();
        self.restart_telegram_sender()?;
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn initialize() -> Self {
        Self::try_initialize().expect("application runtime initialization refused")
    }

    pub(crate) fn try_initialize() -> Result<Self, String> {
        #[cfg(target_os = "linux")]
        {
            let containment = crate::executor::LinuxExecutionContainment::from_launch_arguments(
                std::env::args_os().skip(1),
            )?;
            Ok(Self::initialize_with_containment(
                portable_root(),
                containment,
            ))
        }
        #[cfg(not(target_os = "linux"))]
        Ok(Self::initialize_at(portable_root()))
    }

    /// Initialize runtime state for an explicit portable root.
    ///
    /// The archive database is intentionally decoupled from the download
    /// directory setup: `config/archive.sqlite3` is created on every launch so
    /// the job list and SQLite status work before the user has selected a
    /// download directory. Archiving itself remains gated on
    /// `download_setup_required` at the command boundary.
    #[cfg(any(test, not(target_os = "linux")))]
    pub(crate) fn initialize_at(portable_root: PathBuf) -> Self {
        Self::initialize_with_containment(
            portable_root,
            #[cfg(target_os = "linux")]
            None,
        )
    }

    pub(crate) fn initialize_with_containment(
        portable_root: PathBuf,
        #[cfg(target_os = "linux")] containment: Option<crate::executor::LinuxExecutionContainment>,
    ) -> Self {
        let paths = PortablePaths::from_root(portable_root.clone());
        let (config, config_error) = AppConfig::load(&paths);
        let database_path = config.database_path(&paths);
        let cache_root = config.cache_path(&paths);
        let staging_root = cache_root.join("staging");
        let download_root = config.download_path(&paths);
        let logs_root = config.logs_path(&paths);
        let download_setup_required = !download_root.is_dir();
        let _ = paths.ensure_runtime_dirs();
        let log_file = LogFile::open(
            &logs_root,
            config.logging.effective_level(),
            config.logging.max_files,
        )
        .map(|log| log.with_secrets(config.log_secrets()))
        .ok();
        if let Some(log) = log_file.as_ref() {
            crate::runtime_cookies::install_diagnostic_log(log.clone());
            // Record how the effective level was chosen, otherwise a user who
            // wonders why a pre-release is verbose has no way to tell the
            // channel default apart from an inherited setting.
            let _ = log.append(
                crate::config::LogLevel::Info,
                &format!(
                    "application runtime initialized (channel={} channel_default={} effective_level={} user_override={})",
                    crate::build_channel::release_channel().as_str(),
                    crate::build_channel::channel_default_log_level().as_str(),
                    config.logging.effective_level().as_str(),
                    config
                        .logging
                        .level
                        .map(|level| level.as_str())
                        .unwrap_or("none"),
                ),
            );
        }
        let database = (|| {
            std::fs::create_dir_all(database_path.parent()?).ok()?;
            Database::open(&database_path).ok()
        })();
        let database_ready = database.is_some();
        // The configuration error is consumed by `database_error` below, so the
        // diagnostic copy is taken before that happens.
        let config_error_diagnostic = config_error.clone();
        let database_error = if let Some(error) = config_error {
            Some(error)
        } else if database_ready {
            None
        } else {
            Some("failed to initialize archive database".to_owned())
        };

        let state = Self {
            portable_root,
            cache_root,
            download_root: download_root.clone(),
            logs_root,
            download_setup_required,
            config: config.clone(),
            log_file,
            database,
            database_ready,
            database_error,
            executor: {
                let config = executor_config(
                    &paths.root,
                    &config,
                    database_path,
                    staging_root.clone(),
                    download_root.clone(),
                );
                #[cfg(target_os = "linux")]
                if let Some(containment) = containment {
                    ExecutorRuntime::with_linux_containment(config, containment)
                } else {
                    ExecutorRuntime::with_config(config)
                }
                #[cfg(not(target_os = "linux"))]
                ExecutorRuntime::with_config(config)
            },
            #[cfg(unix)]
            transport_server: None,
            #[cfg(windows)]
            transport_server: None,
            #[cfg(windows)]
            transport_error: None,
            websocket_server: None,
            websocket_error: None,
            sidecar: None,
            sidecar_error: None,
            batch_cancellations: Arc::new(StdMutex::new(HashMap::new())),
            telegram_worker: None,
            telegram_secrets: None,
            telegram_sender_error: None,
            telegram_batch_error: Arc::new(StdMutex::new(None)),
            telegram_migration_busy: false,
            telegram_progress: Arc::new(StdMutex::new(HashMap::new())),
            migration_notice: None,
            last_migration_auto_save_ms: 0,
        };
        let mut state = state;
        state.debug(
            "runtime",
            &format!(
                "root={} database={} ready={} download_root={} setup_required={} staging={} cache={}",
                state.portable_root.display(),
                state.config.database_path(&paths).display(),
                database_ready,
                state.download_root.display(),
                state.download_setup_required,
                state.cache_root.join("staging").display(),
                state.cache_root.display(),
            ),
        );
        if let Some(error) = &state.database_error {
            state.warn("database", &format!("unavailable: {error}"));
        }
        if let Some(error) = config_error_diagnostic {
            state.warn("config", &error);
        }
        state.debug(
            "network",
            &format!(
                "proxy_mode={} summary={:?} timeouts=extraction:{}s/discovery:{}s/aria2:{}s+tries:{}",
                state.config.network.proxy_mode.as_str(),
                state.config.network.diagnostics(),
                state.config.network.extraction_timeout_seconds,
                state.config.network.discovery_timeout_seconds,
                state.config.network.aria2_idle_timeout_seconds,
                state.config.network.aria2_max_tries,
            ),
        );
        if let Err(error) = state.start_transport() {
            #[cfg(windows)]
            {
                state.transport_error = Some(error.clone());
                state.warn("transport", &format!("start failed: {error}"));
            }
            #[cfg(unix)]
            {
                state.debug("transport", &format!("start failed: {error}"));
            }
        } else {
            state.debug("transport", "browser transport server started");
        }
        state.recover_telegram_archives();
        match state.recover_executor_startup() {
            Ok(()) => {
                state.debug("executor", "startup recovery completed");
                state.reconcile_telegram_plans();
            }
            Err(error) => state.warn("executor", &format!("startup recovery failed: {error}")),
        }
        let _ = state.restart_telegram_sender();
        crate::commands::migration::detect_and_maybe_auto_import(&mut state);
        state
    }
}

pub(crate) fn executor_config(
    root: &std::path::Path,
    config: &AppConfig,
    database_path: PathBuf,
    staging_root: PathBuf,
    archive_root: PathBuf,
) -> crate::executor::ExecutorConfig {
    crate::executor::ExecutorConfig {
        telegram_config_file: Some(crate::portable::PortablePaths::from_root(root).config_file),
        telegram: config.telegram.clone(),
        archive_root,
        staging_root,
        database_path,
        sidecar_program: std::env::var("XARCHIVE_SIDECAR_PROGRAM").ok().or_else(|| {
            let worker = crate::portable::resolve_config_path(root, &config.sidecar.worker);
            worker.is_file().then(|| worker.display().to_string())
        }),
        gallery_dl_program: Some(resolved_gallery_dl_program(root, config)),
        sidecar_args: sidecar_runtime_args(root, config),
        aria2_program: Some(
            std::env::var("XARCHIVE_ARIA2_PROGRAM")
                .ok()
                .unwrap_or_else(|| {
                    crate::portable::resolve_config_path(root, &config.sidecar.aria2)
                        .display()
                        .to_string()
                }),
        ),
        use_aria2: true,
        network: crate::executor::ExecutorNetworkConfig::from_seconds(
            config.network.transfer_timeout_seconds,
            config.network.telegram_timeout_seconds,
            config.network.aria2_connect_timeout_seconds,
            config.network.aria2_idle_timeout_seconds,
            config.network.aria2_max_tries,
            config.network.extraction_timeout_seconds,
            config.network.discovery_timeout_seconds,
        )
        .with_proxy(config.network.proxy_mode, config.network.normalized_proxy()),
    }
}

fn resolved_gallery_dl_program(root: &std::path::Path, config: &AppConfig) -> String {
    std::env::var("XARCHIVE_GALLERY_DL_PROGRAM")
        .ok()
        .unwrap_or_else(|| {
            crate::portable::resolve_config_path(root, &config.sidecar.gallery_dl)
                .display()
                .to_string()
        })
}

fn resolve_browser_tool_compatibility(
    aria2_program: Option<&str>,
    gallery_dl_program: Option<&str>,
    use_aria2: bool,
) -> Result<crate::executor::ToolCompatibility, String> {
    if use_aria2 {
        let aria2 = aria2_program
            .map(|program| crate::production::resolved_tool_version(program, &["--version"]))
            .transpose()?;
        if aria2_program.is_some() && aria2.is_none() {
            return Err("aria2 tool identity is unavailable".to_owned());
        }
        Ok(crate::executor::ToolCompatibility {
            aria2,
            gallery_dl: None,
        })
    } else {
        let gallery_dl = gallery_dl_program
            .map(|program| crate::production::resolved_tool_version(program, &["--version"]))
            .transpose()?;
        if gallery_dl_program.is_some() && gallery_dl.is_none() {
            return Err("gallery-dl tool identity is unavailable".to_owned());
        }
        Ok(crate::executor::ToolCompatibility {
            aria2: None,
            gallery_dl,
        })
    }
}

#[cfg(test)]
mod browser_tool_compatibility_tests {
    use super::{
        configured_sidecar_args, resolve_browser_tool_compatibility, resolved_gallery_dl_program,
    };
    use crate::config::AppConfig;

    #[test]
    fn browser_compatibility_uses_the_selected_production_tool_identity() {
        let compatibility = resolve_browser_tool_compatibility(
            Some("/missing/aria2c"),
            Some("/missing/gallery-dl"),
            true,
        )
        .unwrap_err();
        assert_eq!(compatibility, "downloader version probe failed");

        let compatibility = resolve_browser_tool_compatibility(None, None, false)
            .expect("empty historical browser args do not require probing");
        assert_eq!(compatibility.aria2, None);
        assert_eq!(compatibility.gallery_dl, None);
    }

    #[test]
    fn resolved_gallery_program_matches_the_sidecar_default_argument() {
        let root = std::env::temp_dir().join("xarchive-browser-tool-identity");
        let config = AppConfig::default();
        let program = resolved_gallery_dl_program(&root, &config);
        let sidecar_args = configured_sidecar_args(&root, &config);
        assert_eq!(sidecar_args, vec!["--gallery-dl", &program]);
    }
}

pub(crate) fn configured_sidecar_args(root: &std::path::Path, config: &AppConfig) -> Vec<String> {
    if let Ok(raw) = std::env::var("XARCHIVE_SIDECAR_ARGS") {
        return serde_json::from_str(&raw).unwrap_or_default();
    }
    let gallery = resolved_gallery_dl_program(root, config);
    vec!["--gallery-dl".to_owned(), gallery]
}

pub(crate) fn sidecar_runtime_args(root: &std::path::Path, config: &AppConfig) -> Vec<String> {
    let mut args = configured_sidecar_args(root, config);
    args.extend(config.network.sidecar_args());
    args
}

impl Drop for RuntimeState {
    fn drop(&mut self) {
        self.stop_telegram_worker(std::time::Duration::from_secs(2));
        // Keep the executor worker lifetime bounded by the application runtime.
        let _ = self.executor.shutdown_in_place();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod executor_transport;
    mod sidecar_args;
    mod startup_recovery;
    mod telegram_provider;
}
