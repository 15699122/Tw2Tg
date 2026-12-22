use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::thread;

use xarchive_core::{ErrorClass, classify_error, decide_retry};

#[cfg(any(target_os = "linux", windows))]
use crate::executor::ProductionCoordinator;
use crate::executor::{
    ExecutorError, ExecutorEvent, JobPersistence, SessionExecutionBoundary, SessionRunOutcome,
    StorageJobPersistence, resolve_session_run,
};

use super::ArchiveApplicationService;

const MAX_SCHEDULE_RESCHEDULE_ATTEMPTS: usize = 3000;
const SCHEDULE_RESCHEDULE_DELAY: std::time::Duration = std::time::Duration::from_millis(200);

#[derive(Debug, Default, Clone, PartialEq, Eq, serde::Serialize)]
pub struct QueuePauseState {
    pub paused: bool,
    pub reason: Option<String>,
    pub error_class: Option<String>,
    pub job_id: Option<String>,
    pub paused_at: Option<String>,
}

static QUEUE_PAUSE_STATE: OnceLock<Mutex<QueuePauseState>> = OnceLock::new();

fn queue_pause_lock() -> &'static Mutex<QueuePauseState> {
    QUEUE_PAUSE_STATE.get_or_init(|| Mutex::new(QueuePauseState::default()))
}

pub fn current_queue_pause_state() -> QueuePauseState {
    queue_pause_lock()
        .lock()
        .map(|guard| guard.clone())
        .unwrap_or_default()
}

pub fn pause_download_queue(job_id: &str, class: ErrorClass, reason: &str) -> QueuePauseState {
    let state = QueuePauseState {
        paused: true,
        reason: Some(reason.to_owned()),
        error_class: Some(class.as_str().to_owned()),
        job_id: Some(job_id.to_owned()),
        paused_at: Some(crate::clock::now_iso()),
    };
    if let Ok(mut guard) = queue_pause_lock().lock() {
        *guard = state.clone();
    }
    state
}

pub fn resume_download_queue() -> QueuePauseState {
    let state = QueuePauseState::default();
    if let Ok(mut guard) = queue_pause_lock().lock() {
        *guard = state.clone();
    }
    state
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AutoRetryAction {
    RetryAfter {
        delay: std::time::Duration,
        next_attempt: u32,
        error_class: ErrorClass,
    },
    StopAndNotify {
        error_class: ErrorClass,
        stop_reason: String,
        pause_queue: bool,
        requires_attention: bool,
    },
}

pub fn evaluate_auto_retry(
    config: &crate::config::AutoRetryConfig,
    error_code: &str,
    error_message: &str,
    attempt: u32,
) -> AutoRetryAction {
    let class = classify_error(error_code, error_message);
    let policy = config.retry_policy();
    let decision = decide_retry(policy, class, attempt);

    if decision.retry {
        return AutoRetryAction::RetryAfter {
            delay: decision.delay,
            next_attempt: attempt + 1,
            error_class: class,
        };
    }

    let pause_queue = class.should_pause_queue() && config.pause_queue_on_rate_limit;
    let stop_reason = if class == ErrorClass::RateLimited {
        if pause_queue {
            "rate_limited_queue_paused".to_owned()
        } else {
            "rate_limited".to_owned()
        }
    } else if class == ErrorClass::Authentication {
        "authentication_required".to_owned()
    } else if class.is_retryable() && config.enabled && attempt >= config.max_attempts {
        format!("max_attempts_exhausted ({})", config.max_attempts)
    } else if class.is_retryable() && !config.enabled {
        "auto_retry_disabled".to_owned()
    } else {
        class.as_str().to_owned()
    };

    let requires_attention = class.requires_attention() || (class.is_retryable() && config.enabled);

    AutoRetryAction::StopAndNotify {
        error_class: class,
        stop_reason,
        pause_queue,
        requires_attention,
    }
}

fn load_runtime_auto_retry_config(database_path: &Path) -> crate::config::AutoRetryConfig {
    let Some(portable_root) = database_path.parent().and_then(Path::parent) else {
        return crate::config::AutoRetryConfig::default();
    };
    let paths = crate::portable::PortablePaths::from_root(portable_root.to_path_buf());
    crate::config::AppConfig::load(&paths).0.auto_retry
}

pub(super) fn run_scheduled_session(
    service: ArchiveApplicationService,
    database_path: PathBuf,
    job_id: String,
    #[cfg(windows)] initial_workspace: xarchive_workflow::maintenance::WorkspaceGuard,
) {
    #[cfg(windows)]
    let mut initial_workspace = Some(initial_workspace);

    #[cfg(not(any(unix, windows)))]
    {
        match StorageJobPersistence::open(&database_path) {
            Ok(mut persistence) => {
                if let Err(error) =
                    service.execute_persisted_from_factory(&mut persistence, &job_id)
                {
                    eprintln!("[xarchive-schedule] job={job_id} execution failed: {error}");
                    record_scheduled_failure_if_unupdated(&database_path, &job_id, &error);
                }
            }
            Err(error) => {
                eprintln!("[xarchive-schedule] job={job_id} failed to open persistence: {error}");
            }
        }
        return;
    }

    #[cfg(any(unix, windows))]
    let mut retry_attempt: u32 = 0;

    #[cfg(any(unix, windows))]
    for attempt in 0..MAX_SCHEDULE_RESCHEDULE_ATTEMPTS {
        if current_queue_pause_state().paused {
            eprintln!("[xarchive-schedule] job={job_id} waiting because download queue is paused");
            thread::sleep(std::time::Duration::from_secs(2));
            continue;
        }
        let persistence = match StorageJobPersistence::open(&database_path) {
            Ok(persistence) => persistence,
            Err(error) => {
                eprintln!(
                    "[xarchive-schedule] job={job_id} failed to open persistence on attempt {attempt}: {error}"
                );
                return;
            }
        };
        #[cfg(unix)]
        let coordinator = ProductionCoordinator::open(&database_path);
        #[cfg(windows)]
        let coordinator = match initial_workspace.take() {
            Some(workspace) => ProductionCoordinator::from_admission(&database_path, workspace),
            None => ProductionCoordinator::open_from_workspace(&database_path),
        };
        let coordinator = match coordinator {
            Ok(coordinator) => coordinator,
            Err(error) => {
                eprintln!("[xarchive-schedule] job={job_id} failed to open coordinator: {error}");
                record_scheduled_failure_if_unupdated(&database_path, &job_id, &error);
                return;
            }
        };
        #[cfg(unix)]
        let archive_root = database_path
            .parent()
            .and_then(Path::parent)
            .unwrap_or(Path::new("."))
            .to_owned();
        #[cfg(windows)]
        let archive_root = service.archive_root.clone().unwrap_or_else(|| {
            database_path
                .parent()
                .and_then(Path::parent)
                .unwrap_or(Path::new("."))
                .to_owned()
        });
        let boundary =
            SessionExecutionBoundary::new(service.clone(), persistence, coordinator, archive_root);
        match boundary
            .execute_on_runner(job_id.clone())
            .and_then(resolve_session_run)
        {
            Ok(SessionRunOutcome::Finished(_))
            | Ok(SessionRunOutcome::StartupCleanupPending { .. }) => return,
            Ok(SessionRunOutcome::Reschedulable { reason, .. }) => {
                eprintln!(
                    "[xarchive-schedule] job={job_id} reschedulable ({reason:?}) on attempt {attempt}"
                );
            }
            Err(ExecutorError::QueueFull) => {
                eprintln!(
                    "[xarchive-schedule] job={job_id} runner queue full on attempt {attempt}"
                );
            }
            Err(error) => {
                let error_code = scheduled_error_code(&error).to_owned();
                let error_message = error.to_string();
                let retry_config = load_runtime_auto_retry_config(&database_path);
                match evaluate_auto_retry(&retry_config, &error_code, &error_message, retry_attempt)
                {
                    AutoRetryAction::RetryAfter {
                        delay,
                        next_attempt,
                        error_class,
                    } => {
                        retry_attempt = next_attempt;
                        eprintln!(
                            "[xarchive-schedule] job={job_id} transient failure ({error_class:?}, code={error_code}); retrying attempt {retry_attempt}/{} after {}s",
                            retry_config.max_attempts,
                            delay.as_secs()
                        );
                        thread::sleep(delay);
                        continue;
                    }
                    AutoRetryAction::StopAndNotify {
                        error_class,
                        stop_reason,
                        pause_queue,
                        requires_attention,
                    } => {
                        if pause_queue {
                            pause_download_queue(
                                &job_id,
                                error_class,
                                &format!("{error_code}: {error_message}"),
                            );
                        }
                        if requires_attention {
                            eprintln!(
                                "[xarchive-schedule] ATTENTION job={job_id} stopped ({stop_reason}): {error_code}: {error_message}"
                            );
                        } else {
                            eprintln!(
                                "[xarchive-schedule] job={job_id} execution failed ({stop_reason}): {error}"
                            );
                        }
                        record_scheduled_failure_if_unupdated(&database_path, &job_id, &error);
                        return;
                    }
                }
            }
        }
        thread::sleep(SCHEDULE_RESCHEDULE_DELAY);
    }

    #[cfg(any(unix, windows))]
    eprintln!(
        "[xarchive-schedule] job={job_id} remained reschedulable after {MAX_SCHEDULE_RESCHEDULE_ATTEMPTS} attempts; leaving QUEUED"
    );
}

fn scheduled_error_code(error: &ExecutorError) -> &str {
    match error {
        ExecutorError::Closed => "EXECUTOR_UNAVAILABLE",
        ExecutorError::QueueFull => "EXECUTOR_QUEUE_FULL",
        ExecutorError::ResponseClosed => "EXECUTOR_RESPONSE_CLOSED",
        ExecutorError::UnknownJob(_) => "EXECUTOR_UNKNOWN_JOB",
        ExecutorError::InvalidTransition { .. } => "EXECUTOR_INVALID_TRANSITION",
        ExecutorError::Persistence(_) => "EXECUTOR_PERSISTENCE_FAILED",
        ExecutorError::Execution { error_code, .. } => error_code.as_str(),
    }
}

fn record_scheduled_failure_if_unupdated(
    database_path: &Path,
    job_id: &str,
    error: &ExecutorError,
) {
    if matches!(
        error,
        ExecutorError::Execution {
            persistence_already_updated: true,
            ..
        }
    ) {
        return;
    }
    let Ok(mut persistence) = StorageJobPersistence::open(database_path) else {
        eprintln!(
            "[xarchive-schedule] job={job_id} failed to open persistence to record failure: {error}"
        );
        return;
    };
    let Ok(snapshot) = persistence.snapshot(job_id) else {
        return;
    };
    if snapshot.state.is_terminal() {
        return;
    }
    let error_code = scheduled_error_code(error).to_owned();
    let error_message = error.to_string();
    if let Err(persist_error) = persistence.fail(job_id, &error_code, &error_message) {
        eprintln!(
            "[xarchive-schedule] job={job_id} failed to persist terminal failure: {persist_error}"
        );
        return;
    }
    let _ = persistence.record_event(
        job_id,
        ExecutorEvent::DownloadFailed {
            error_code,
            error_message,
        },
    );
}
