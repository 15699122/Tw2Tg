use std::path::PathBuf;
use std::thread;

use xarchive_core::JobState;

use crate::executor::{
    ArchiveJobRequest, CancellationToken, ExecutorError, ExecutorEvent, JobExecution,
    JobExecutionResult, JobPersistence, JobSnapshot, StorageJobPersistence, SubmitResult,
};

use super::ArchiveApplicationService;
use super::scheduling::run_scheduled_session;

impl ArchiveApplicationService {
    pub fn submit_persisted<P: JobPersistence>(
        &self,
        persistence: &mut P,
        request: ArchiveJobRequest,
    ) -> Result<SubmitResult, ExecutorError> {
        let result = persistence.create_or_reuse(&request)?;
        if result.created {
            if let Err(error) = self.executor.submit(request) {
                if matches!(error, ExecutorError::Closed) {
                    let failure_message = error.to_string();
                    persistence.fail(
                        &result.job.job_id,
                        "EXECUTOR_UNAVAILABLE",
                        &failure_message,
                    )?;
                    persistence.record_event(
                        &result.job.job_id,
                        ExecutorEvent::DownloadFailed {
                            error_code: "EXECUTOR_UNAVAILABLE".to_owned(),
                            error_message: failure_message,
                        },
                    )?;
                }
                // QueueFull is normal bounded backpressure. The durable Job stays
                // QUEUED so a later batch pass can retry the same submission;
                // only a closed executor is an unavailable/failed condition.
                return Err(error);
            }
            persistence.record_event(
                &result.job.job_id,
                ExecutorEvent::Submitted {
                    job_id: result.job.job_id.clone(),
                },
            )?;
        } else {
            persistence.record_event(
                &result.job.job_id,
                ExecutorEvent::Reused {
                    job_id: result.job.job_id.clone(),
                },
            )?;
        }
        Ok(result)
    }

    /// Submit a persisted Job and schedule its production execution without
    /// waiting for Sidecar, filesystem, or commit I/O to finish.
    ///
    /// The caller owns the short-lived persistence transaction. The scheduled
    /// execution opens its own SQLite context and re-loads the immutable
    /// execution spec by Job ID, so transport and Tauri command callers can
    /// return the initial Job snapshot immediately.
    pub fn submit_and_schedule_persisted<P: JobPersistence>(
        &self,
        persistence: &mut P,
        request: ArchiveJobRequest,
        database_path: PathBuf,
    ) -> Result<SubmitResult, ExecutorError> {
        #[cfg(windows)]
        let workspace = {
            let lock_dir = database_path.parent().ok_or_else(|| {
                ExecutorError::Persistence("database path has no parent".to_owned())
            })?;
            if !lock_dir.is_dir() {
                return Err(ExecutorError::Execution {
                    error_code: "WORKSPACE_ADMISSION_UNAVAILABLE".to_owned(),
                    error_message: "database directory is unavailable".to_owned(),
                    persistence_already_updated: false,
                });
            }
            let lock_dir = lock_dir.join("locks");
            xarchive_workflow::maintenance::WorkspaceGuard::try_enter(&lock_dir).map_err(
                |error| ExecutorError::Execution {
                    error_code: "WORKSPACE_ADMISSION_UNAVAILABLE".to_owned(),
                    error_message: error.to_string(),
                    persistence_already_updated: false,
                },
            )?
        };
        let result = self.submit_persisted(persistence, request)?;
        if result.created
            && let Err(error) = self.schedule_persisted(
                database_path,
                result.job.job_id.clone(),
                #[cfg(windows)]
                workspace,
            )
        {
            // Do not disguise an orchestration/storage failure as a download
            // failure. QueueFull remains non-failing bounded backpressure in
            // submit_persisted. A detached-thread setup error has no retry
            // owner yet, so persist its established explicit failure result.
            let failure_message = error.to_string();
            persistence.fail(
                &result.job.job_id,
                "EXECUTOR_SCHEDULE_FAILED",
                &failure_message,
            )?;
            persistence.record_event(
                &result.job.job_id,
                ExecutorEvent::DownloadFailed {
                    error_code: "EXECUTOR_SCHEDULE_FAILED".to_owned(),
                    error_message: failure_message,
                },
            )?;
            return Err(error);
        }
        Ok(result)
    }

    /// Schedule one persisted Job on a detached orchestration thread.
    ///
    /// The thread only coordinates persistence and the existing bounded
    /// executor/runner. Long-running archive I/O remains owned by the
    /// executor's execution port and never runs under RuntimeState's mutex.
    pub(in crate::executor) fn schedule_persisted(
        &self,
        database_path: PathBuf,
        job_id: String,
        #[cfg(windows)] workspace: xarchive_workflow::maintenance::WorkspaceGuard,
    ) -> Result<(), ExecutorError> {
        // Fail before detaching the thread when the target database cannot be
        // opened. This is an orchestration failure, distinct from bounded queue
        // rejection (handled before any execution claim).
        StorageJobPersistence::open(&database_path).map_err(|error| ExecutorError::Execution {
            error_code: "EXECUTOR_SCHEDULE_FAILED".to_owned(),
            error_message: format!("failed to open persistence for Job {job_id}: {error}"),
            persistence_already_updated: false,
        })?;

        let service = self.clone();
        thread::Builder::new()
            .name(format!("xarchive-job-schedule-{job_id}"))
            .spawn(move || {
                run_scheduled_session(
                    service,
                    database_path,
                    job_id,
                    #[cfg(windows)]
                    workspace,
                );
            })
            .map(|_| ())
            .map_err(|error| ExecutorError::Execution {
                error_code: "EXECUTOR_SCHEDULE_FAILED".to_owned(),
                error_message: error.to_string(),
                persistence_already_updated: false,
            })
    }

    pub fn query_persisted<P: JobPersistence>(
        &self,
        persistence: &P,
        job_id: &str,
    ) -> Result<JobSnapshot, ExecutorError> {
        persistence.snapshot(job_id)
    }

    pub fn execute_persisted<P, E>(
        &self,
        persistence: &mut P,
        execution: &mut E,
        job_id: &str,
    ) -> Result<JobSnapshot, ExecutorError>
    where
        P: JobPersistence,
        E: JobExecution,
    {
        let current = persistence.snapshot(job_id)?;
        if current.state.is_terminal() {
            return Ok(current);
        }
        if current.state == JobState::Interrupted {
            persistence.persist_state(&JobSnapshot {
                state: JobState::Validating,
                ..current.clone()
            })?;
        }

        let mut running = current.clone();
        let required_states = match running.state {
            JobState::Queued => vec![
                JobState::Validating,
                JobState::MetadataReady,
                JobState::Downloading,
            ],
            JobState::Validating => vec![JobState::MetadataReady, JobState::Downloading],
            JobState::MetadataReady => vec![JobState::Downloading],
            JobState::Downloading => Vec::new(),
            _ => Vec::new(),
        };
        for next in required_states {
            let previous = running.state;
            previous
                .transition_to(next)
                .map_err(|_| ExecutorError::InvalidTransition {
                    from: previous,
                    to: next,
                })?;
            running.state = next;
            persistence.persist_state(&running)?;
            persistence.record_event(
                job_id,
                ExecutorEvent::StateChanged {
                    from: previous,
                    to: next,
                },
            )?;
        }

        let cancellation = CancellationToken::new();
        match execution
            .execute(&running, &cancellation)
            .and_then(JobExecutionResult::require_finalized)
        {
            Ok(result) => {
                let current = persistence.snapshot(job_id)?;
                if current.state == JobState::Interrupted || cancellation.is_cancelled() {
                    return Ok(current);
                }
                if result.state_already_updated && current.state == JobState::Complete {
                    return Ok(current);
                }
                let downloaded = JobSnapshot {
                    state: JobState::Downloaded,
                    ..running
                };
                if !result.state_already_updated || current.state != JobState::Downloaded {
                    persistence.persist_state(&downloaded)?;
                    persistence.record_event(
                        job_id,
                        ExecutorEvent::StateChanged {
                            from: current.state,
                            to: JobState::Downloaded,
                        },
                    )?;
                }
                if !result.download_event_recorded {
                    persistence.record_event(
                        job_id,
                        ExecutorEvent::DownloadCompleted {
                            files_copied: result.files_copied,
                        },
                    )?;
                }
                self.complete_persisted(persistence, job_id, &result.archive_directory)
            }
            Err(error) => {
                persistence.fail(job_id, &error.error_code, &error.error_message)?;
                persistence.record_event(
                    job_id,
                    ExecutorEvent::DownloadFailed {
                        error_code: error.error_code,
                        error_message: error.error_message,
                    },
                )?;
                persistence.snapshot(job_id)
            }
        }
    }

    pub fn execute_persisted_on_worker<P: JobPersistence>(
        &self,
        persistence: &mut P,
        job_id: &str,
        execution: Box<dyn JobExecution>,
    ) -> Result<JobSnapshot, ExecutorError> {
        let current = persistence.snapshot(job_id)?;
        if current.state.is_terminal() || current.state == JobState::Interrupted {
            return Ok(current);
        }
        // Runner admission must precede the durable attempt/state claim. When
        // the single-active runner is saturated we leave the Job queued and
        // reschedulable: no attempt is incremented and no FAILED is persisted.
        let _reservation = if self.executor.runner_try_admit() {
            self.executor.owned_runner_admission()
        } else {
            return Err(ExecutorError::QueueFull);
        };
        let mut running = current.clone();
        let mut transitions = match running.state {
            JobState::Queued => vec![
                JobState::Validating,
                JobState::MetadataReady,
                JobState::Downloading,
            ],
            JobState::Validating => vec![JobState::MetadataReady, JobState::Downloading],
            JobState::MetadataReady => vec![JobState::Downloading],
            JobState::Downloading => Vec::new(),
            _ => Vec::new(),
        }
        .into_iter();
        // B2: atomically claim the first running transition together with the
        // attempt increment. A losing claimant returns the winner's snapshot
        // without side effects. A Job already in its running state has no
        // transition to claim, so a plain attempt begin provides the identity
        // used by later fenced writes.
        let attempt = if let Some(first) = transitions.next() {
            let expected_attempt = persistence.current_attempt(job_id)?;
            match persistence.claim_attempt(job_id, expected_attempt, current.state, first)? {
                Some(attempt) => {
                    running.state = first;
                    persistence.record_event(
                        job_id,
                        ExecutorEvent::StateChanged {
                            from: current.state,
                            to: first,
                        },
                    )?;
                    attempt
                }
                None => return persistence.snapshot(job_id),
            }
        } else {
            persistence.begin_attempt(job_id)?
        };
        for next in transitions {
            let previous = running.state;
            previous
                .transition_to(next)
                .map_err(|_| ExecutorError::InvalidTransition {
                    from: previous,
                    to: next,
                })?;
            if !persistence.persist_state_for_attempt(job_id, attempt, previous, next)? {
                // A newer attempt, a durable cancellation, or any other writer
                // already moved the row. This attempt lost the arbitration, so
                // it must stop writing states and events and report the state
                // the winning writer actually left behind.
                return persistence.snapshot(job_id);
            }
            running.state = next;
            persistence.record_event(
                job_id,
                ExecutorEvent::StateChanged {
                    from: previous,
                    to: next,
                },
            )?;
        }

        let run_result = self.executor.execute(job_id, execution);
        // Release the runner slot once the runner interaction is complete. The
        // post-run persistence/archive work below does not occupy the runner.
        drop(_reservation);
        match run_result {
            Ok(result) => {
                let current = persistence.snapshot(job_id)?;
                if current.state == JobState::Interrupted {
                    return Ok(current);
                }
                if !persistence.attempt_is_current(job_id, attempt)? {
                    return Ok(current);
                }
                if result.state_already_updated && current.state == JobState::Complete {
                    return Ok(current);
                }
                // Fence the terminal download write on this attempt too: a
                // concurrent cancellation or newer attempt must not be
                // overwritten by `DOWNLOADING -> DOWNLOADED`.
                if current.state != JobState::Downloaded
                    && !persistence.persist_state_for_attempt(
                        job_id,
                        attempt,
                        JobState::Downloading,
                        JobState::Downloaded,
                    )?
                {
                    return persistence.snapshot(job_id);
                }
                persistence.record_event(
                    job_id,
                    ExecutorEvent::StateChanged {
                        from: JobState::Downloading,
                        to: JobState::Downloaded,
                    },
                )?;
                if !result.download_event_recorded {
                    persistence.record_event(
                        job_id,
                        ExecutorEvent::DownloadCompleted {
                            files_copied: result.files_copied,
                        },
                    )?;
                }
                self.complete_persisted(persistence, job_id, &result.archive_directory)
            }
            Err(error) => {
                if persistence.snapshot(job_id)?.state == JobState::Interrupted {
                    return persistence.snapshot(job_id);
                }
                if !persistence.attempt_is_current(job_id, attempt)? {
                    return persistence.snapshot(job_id);
                }
                if let ExecutorError::Execution {
                    persistence_already_updated: true,
                    ..
                } = &error
                {
                    return persistence.snapshot(job_id);
                }
                let message = error.to_string();
                persistence.fail(job_id, "EXECUTOR_WORKER_FAILED", &message)?;
                persistence.record_event(
                    job_id,
                    ExecutorEvent::DownloadFailed {
                        error_code: "EXECUTOR_WORKER_FAILED".to_owned(),
                        error_message: message,
                    },
                )?;
                persistence.snapshot(job_id)
            }
        }
    }

    pub fn execute_persisted_from_factory<P: JobPersistence>(
        &self,
        persistence: &mut P,
        job_id: &str,
    ) -> Result<JobSnapshot, ExecutorError> {
        let current = persistence.snapshot(job_id)?;
        if current.state.is_terminal() || current.state == JobState::Interrupted {
            return Ok(current);
        }
        // Runner admission must precede the durable attempt/state claim. When
        // the single-active runner is saturated we leave the Job queued and
        // reschedulable: no attempt is incremented and no FAILED is persisted.
        let _reservation = if self.executor.runner_try_admit() {
            self.executor.owned_runner_admission()
        } else {
            return Err(ExecutorError::QueueFull);
        };
        let mut running = current.clone();
        let mut transitions = match running.state {
            JobState::Queued => vec![
                JobState::Validating,
                JobState::MetadataReady,
                JobState::Downloading,
            ],
            JobState::Validating => vec![JobState::MetadataReady, JobState::Downloading],
            JobState::MetadataReady => vec![JobState::Downloading],
            JobState::Downloading => Vec::new(),
            _ => Vec::new(),
        }
        .into_iter();
        // B2: atomically claim the first running transition together with the
        // attempt increment. A losing claimant returns the winner's snapshot
        // without side effects. A Job already in its running state has no
        // transition to claim, so a plain attempt begin provides the identity
        // used by later fenced writes.
        let attempt = if let Some(first) = transitions.next() {
            let expected_attempt = persistence.current_attempt(job_id)?;
            match persistence.claim_attempt(job_id, expected_attempt, current.state, first)? {
                Some(attempt) => {
                    running.state = first;
                    persistence.record_event(
                        job_id,
                        ExecutorEvent::StateChanged {
                            from: current.state,
                            to: first,
                        },
                    )?;
                    attempt
                }
                None => return persistence.snapshot(job_id),
            }
        } else {
            persistence.begin_attempt(job_id)?
        };
        for next in transitions {
            let previous = running.state;
            previous
                .transition_to(next)
                .map_err(|_| ExecutorError::InvalidTransition {
                    from: previous,
                    to: next,
                })?;
            if !persistence.persist_state_for_attempt(job_id, attempt, previous, next)? {
                // A newer attempt, a durable cancellation, or any other writer
                // already moved the row. This attempt lost the arbitration, so
                // it must stop writing states and events and report the state
                // the winning writer actually left behind.
                return persistence.snapshot(job_id);
            }
            running.state = next;
            persistence.record_event(
                job_id,
                ExecutorEvent::StateChanged {
                    from: previous,
                    to: next,
                },
            )?;
        }

        let run_result = self.executor.run_job(job_id, running.clone());
        // Release the runner slot once the runner interaction is complete. The
        // post-run persistence/archive work below does not occupy the runner,
        // so the next Job may start downloading while this one finalizes.
        drop(_reservation);
        match run_result {
            Ok(result) => {
                let current = persistence.snapshot(job_id)?;
                if !persistence.attempt_is_current(job_id, attempt)? {
                    return Ok(current);
                }
                if result.state_already_updated && current.state == JobState::Complete {
                    return Ok(current);
                }
                // Fence the terminal download write on this attempt too: a
                // concurrent cancellation or newer attempt must not be
                // overwritten by `DOWNLOADING -> DOWNLOADED`.
                if current.state != JobState::Downloaded
                    && !persistence.persist_state_for_attempt(
                        job_id,
                        attempt,
                        JobState::Downloading,
                        JobState::Downloaded,
                    )?
                {
                    return persistence.snapshot(job_id);
                }
                persistence.record_event(
                    job_id,
                    ExecutorEvent::StateChanged {
                        from: current.state,
                        to: JobState::Downloaded,
                    },
                )?;
                if !result.download_event_recorded {
                    persistence.record_event(
                        job_id,
                        ExecutorEvent::DownloadCompleted {
                            files_copied: result.files_copied,
                        },
                    )?;
                }
                self.complete_persisted(persistence, job_id, &result.archive_directory)
            }
            Err(error) => {
                if !persistence.attempt_is_current(job_id, attempt)? {
                    return persistence.snapshot(job_id);
                }
                if let ExecutorError::Execution {
                    persistence_already_updated: true,
                    ..
                } = &error
                {
                    return persistence.snapshot(job_id);
                }
                let message = error.to_string();
                persistence.fail(job_id, "EXECUTOR_WORKER_FAILED", &message)?;
                persistence.record_event(
                    job_id,
                    ExecutorEvent::DownloadFailed {
                        error_code: "EXECUTOR_WORKER_FAILED".to_owned(),
                        error_message: message,
                    },
                )?;
                persistence.snapshot(job_id)
            }
        }
    }
}
