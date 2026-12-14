//! `ArchiveApplicationService`: the archive-facing application service.
//!
//! Split out of `executor/runtime.rs` without changing behaviour, the module path
//! or the visibility of any item. `executor.rs` re-exports
//! `ArchiveApplicationService` through the parent, so every existing path keeps
//! resolving.
//!
//! Invariants that must not move (Plan §3):
//!
//! * the service delegates admission and cancellation to `JobExecutorHandle`; it
//!   never queues work itself and never admits twice for one submission.
//! * a durable attempt/state claim happens inside the handle, so a response here
//!   never precedes the claim or the teardown it implies.
//! * V2 enrollment stays closed unless it was explicitly provisioned; this module
//!   does not infer it from the environment.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::thread;

use xarchive_core::{ErrorClass, JobState, classify_error, decide_retry};

#[cfg(any(target_os = "linux", windows))]
use super::super::ProductionCoordinator;
use super::super::{
    ArchiveJobRequest, CancelArbitration, CancellationToken, CommitRecoveryBatchResult,
    CommitRecoveryDecision, CommitRecoveryFacts, CommitRecoveryFactsProvider, ExecutorError,
    ExecutorEvent, JobExecution, JobExecutionResult, JobPersistence, JobSnapshot,
    SessionExecutionBoundary, SessionRunOutcome, StorageJobPersistence, SubmitResult,
    resolve_session_run,
};
use super::{JobExecutor, JobExecutorHandle};

#[derive(Clone)]
pub struct ArchiveApplicationService {
    pub(in crate::executor) executor: JobExecutorHandle,
    pub(in crate::executor) v2_enrollment: bool,
    #[cfg(windows)]
    pub(in crate::executor) archive_root: Option<PathBuf>,
}

impl ArchiveApplicationService {
    pub fn new(executor: &JobExecutor) -> Self {
        Self {
            executor: executor.handle(),
            v2_enrollment: false,
            #[cfg(windows)]
            archive_root: None,
        }
    }

    pub fn submit(&self, request: ArchiveJobRequest) -> Result<SubmitResult, ExecutorError> {
        self.executor.submit(request)
    }

    pub fn query(&self, job_id: &str) -> Result<JobSnapshot, ExecutorError> {
        self.executor.snapshot(job_id)
    }

    pub fn cancel(&self, job_id: &str) -> Result<JobSnapshot, ExecutorError> {
        self.executor.cancel(job_id)
    }

    pub fn recover(&self, jobs: Vec<JobSnapshot>) -> Result<Vec<JobSnapshot>, ExecutorError> {
        self.executor.recover(jobs)
    }

    pub fn shutdown(&self) -> Result<(), ExecutorError> {
        self.executor.shutdown()
    }

    pub fn events(&self, job_id: &str) -> Result<Vec<ExecutorEvent>, ExecutorError> {
        self.executor.events(job_id)
    }

    pub fn run_job(
        &self,
        job_id: &str,
        snapshot: JobSnapshot,
    ) -> Result<JobExecutionResult, ExecutorError> {
        self.executor.run_job(job_id, snapshot)
    }

    pub fn submit_persisted<P: JobPersistence>(
        &self,
        persistence: &mut P,
        request: ArchiveJobRequest,
    ) -> Result<SubmitResult, ExecutorError> {
        persistence.configure_v2_enrollment(self.v2_enrollment);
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

    pub fn recover_persisted<P: JobPersistence>(
        &self,
        persistence: &mut P,
    ) -> Result<Vec<JobSnapshot>, ExecutorError> {
        let candidates = persistence.list_recovery_candidates()?;
        for candidate in &candidates {
            if !persistence.has_execution_spec(&candidate.job_id)? {
                persistence.fail(
                    &candidate.job_id,
                    "EXECUTION_SPEC_MISSING",
                    "archive execution spec is missing; recovery cannot reconstruct the request",
                )?;
                persistence.record_event(
                    &candidate.job_id,
                    ExecutorEvent::DownloadFailed {
                        error_code: "EXECUTION_SPEC_MISSING".to_owned(),
                        error_message: "archive execution spec is missing; recovery cannot reconstruct the request".to_owned(),
                    },
                )?;
            }
        }
        let previous_states = candidates
            .iter()
            .map(|snapshot| (snapshot.job_id.clone(), snapshot.state))
            .collect::<HashMap<_, _>>();
        let recovered = self.executor.recover(candidates)?;
        for snapshot in &recovered {
            persistence.persist_state(snapshot)?;
            persistence.record_event(
                &snapshot.job_id,
                ExecutorEvent::Recovered {
                    from: previous_states
                        .get(&snapshot.job_id)
                        .copied()
                        .unwrap_or(JobState::Interrupted),
                    to: snapshot.state,
                },
            )?;
        }
        Ok(recovered)
    }

    pub fn cancel_persisted<P: JobPersistence>(
        &self,
        persistence: &mut P,
        job_id: &str,
    ) -> Result<JobSnapshot, ExecutorError> {
        let current = persistence.snapshot(job_id)?;
        if current.state.is_terminal() || current.state == JobState::Interrupted {
            return Ok(current);
        }
        // A durable PREPARED/COMMITTED archive boundary means the archive
        // commit owns the job: refuse the cancellation without stopping the
        // writer, so the commit can finish.
        if persistence.archive_commit_started(job_id)? {
            return Ok(current);
        }
        // Stop the writer before the durable decision so nothing keeps writing
        // once cancellation is decided. The decision itself re-checks the
        // commit boundary inside its transaction, so a prepare that landed in
        // the meantime is never overwritten by a cancelled state.
        let stopped = self.executor.cancel(job_id)?;
        match persistence.persist_cancellation(job_id)? {
            CancelArbitration::Cancelled => {
                persistence.record_event(
                    job_id,
                    ExecutorEvent::StateChanged {
                        from: current.state,
                        to: JobState::Cancelled,
                    },
                )?;
                Ok(stopped)
            }
            // The commit boundary won the race. The durable journal keeps the
            // job non-cancelled and replay completes the commit; no cancelled
            // state or event is written.
            CancelArbitration::CommitWins | CancelArbitration::AlreadyDecided => {
                persistence.snapshot(job_id)
            }
        }
    }

    pub fn interrupt_persisted<P: JobPersistence>(
        &self,
        persistence: &mut P,
    ) -> Result<(), ExecutorError> {
        let active_jobs = persistence
            .list_recovery_candidates()?
            .into_iter()
            .filter(|snapshot| snapshot.state.is_active())
            .collect::<Vec<_>>();
        for current in active_jobs {
            let interrupted = JobSnapshot {
                job_id: current.job_id.clone(),
                tweet_id: current.tweet_id.clone(),
                state: JobState::Interrupted,
            };
            persistence.persist_state(&interrupted)?;
            persistence.record_event(
                &current.job_id,
                ExecutorEvent::StateChanged {
                    from: current.state,
                    to: JobState::Interrupted,
                },
            )?;
            persistence.record_event(
                &current.job_id,
                ExecutorEvent::ShutdownInterrupted {
                    from: current.state,
                    to: JobState::Interrupted,
                },
            )?;
        }
        Ok(())
    }

    pub fn shutdown_persisted<P: JobPersistence>(
        &self,
        persistence: &mut P,
    ) -> Result<(), ExecutorError> {
        self.interrupt_persisted(persistence)?;
        self.executor.shutdown()
    }

    pub fn complete_persisted<P: JobPersistence>(
        &self,
        persistence: &mut P,
        job_id: &str,
        archive_directory: &str,
    ) -> Result<JobSnapshot, ExecutorError> {
        let current = persistence.snapshot(job_id)?;
        if current.state == JobState::Complete {
            return Ok(current);
        }
        current
            .state
            .transition_to(JobState::Complete)
            .map_err(|_| ExecutorError::InvalidTransition {
                from: current.state,
                to: JobState::Complete,
            })?;
        let completed = JobSnapshot {
            job_id: current.job_id,
            tweet_id: current.tweet_id,
            state: JobState::Complete,
        };
        persistence.persist_state(&completed)?;
        persistence.record_event(
            job_id,
            ExecutorEvent::Completed {
                archive_directory: archive_directory.to_owned(),
            },
        )?;
        Ok(completed)
    }

    pub fn apply_commit_recovery<P: JobPersistence>(
        &self,
        persistence: &mut P,
        facts: &CommitRecoveryFacts,
        archive_directory: &str,
    ) -> Result<JobSnapshot, ExecutorError> {
        match facts.decide(archive_directory) {
            CommitRecoveryDecision::ResumeStaging
            | CommitRecoveryDecision::Skip
            | CommitRecoveryDecision::NotApplicable => persistence.snapshot(&facts.job_id),
            CommitRecoveryDecision::Complete { archive_directory } => {
                self.complete_persisted(persistence, &facts.job_id, &archive_directory)
            }
            CommitRecoveryDecision::MarkFailed {
                error_code,
                error_message,
            } => {
                let failed = persistence.fail(&facts.job_id, &error_code, &error_message)?;
                persistence.record_event(
                    &facts.job_id,
                    ExecutorEvent::DownloadFailed {
                        error_code,
                        error_message,
                    },
                )?;
                Ok(failed)
            }
        }
    }

    pub fn recover_commit_persisted<P, F>(
        &self,
        persistence: &mut P,
        facts_provider: &F,
        job_id: &str,
        archive_directory: &str,
    ) -> Result<JobSnapshot, ExecutorError>
    where
        P: JobPersistence,
        F: CommitRecoveryFactsProvider,
    {
        let snapshot = persistence.snapshot(job_id)?;
        let facts = facts_provider.facts_for(job_id)?;
        if facts.state != snapshot.state || facts.job_id != snapshot.job_id {
            return Err(ExecutorError::Persistence(
                "commit recovery facts do not match persisted Job snapshot".to_owned(),
            ));
        }
        self.apply_commit_recovery(persistence, &facts, archive_directory)
    }

    pub fn recover_commits_persisted<P, F>(
        &self,
        persistence: &mut P,
        facts_provider: &F,
        archive_directory: &str,
    ) -> Vec<CommitRecoveryBatchResult>
    where
        P: JobPersistence,
        F: CommitRecoveryFactsProvider,
    {
        let mut candidates = match persistence.list_recovery_candidates() {
            Ok(candidates) => candidates,
            Err(error) => {
                return vec![CommitRecoveryBatchResult {
                    job_id: String::new(),
                    result: Err(error),
                }];
            }
        };
        candidates.sort_by(|left, right| left.job_id.cmp(&right.job_id));
        candidates
            .into_iter()
            .map(|candidate| {
                let job_id = candidate.job_id.clone();
                let result = self.recover_commit_persisted(
                    persistence,
                    facts_provider,
                    &job_id,
                    archive_directory,
                );
                CommitRecoveryBatchResult { job_id, result }
            })
            .collect()
    }
}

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

    let requires_attention =
        class.requires_attention() || (class.is_retryable() && config.enabled);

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

fn run_scheduled_session(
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
            eprintln!(
                "[xarchive-schedule] job={job_id} waiting because download queue is paused"
            );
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

#[cfg(test)]
mod auto_retry_tests {
    use super::*;
    use crate::config::AutoRetryConfig;
    use std::time::Duration;

    #[test]
    fn transient_network_error_retries_with_backoff_then_stops() {
        let cfg = AutoRetryConfig {
            enabled: true,
            max_attempts: 3,
            initial_delay_seconds: 5,
            max_delay_seconds: 15,
            pause_queue_on_rate_limit: true,
        };

        assert_eq!(
            evaluate_auto_retry(&cfg, "ARIA2_TIMEOUT", "connection timed out", 0),
            AutoRetryAction::RetryAfter {
                delay: Duration::from_secs(5),
                next_attempt: 1,
                error_class: ErrorClass::NetworkTransient,
            }
        );
        assert_eq!(
            evaluate_auto_retry(&cfg, "HTTP_503", "service unavailable", 1),
            AutoRetryAction::RetryAfter {
                delay: Duration::from_secs(10),
                next_attempt: 2,
                error_class: ErrorClass::NetworkTransient,
            }
        );
        assert_eq!(
            evaluate_auto_retry(&cfg, "TLS_RESET", "tls handshake reset by peer", 2),
            AutoRetryAction::RetryAfter {
                delay: Duration::from_secs(15),
                next_attempt: 3,
                error_class: ErrorClass::NetworkTransient,
            }
        );
        assert_eq!(
            evaluate_auto_retry(&cfg, "TLS_RESET", "tls handshake reset by peer", 3),
            AutoRetryAction::StopAndNotify {
                error_class: ErrorClass::NetworkTransient,
                stop_reason: "max_attempts_exhausted (3)".to_owned(),
                pause_queue: false,
                requires_attention: true,
            }
        );
    }

    #[test]
    fn rate_limit_stops_immediately_and_pauses_queue() {
        let cfg = AutoRetryConfig::default();
        let action = evaluate_auto_retry(&cfg, "HTTP_429", "Too Many Requests", 0);
        assert_eq!(
            action,
            AutoRetryAction::StopAndNotify {
                error_class: ErrorClass::RateLimited,
                stop_reason: "rate_limited_queue_paused".to_owned(),
                pause_queue: true,
                requires_attention: true,
            }
        );

        let paused = pause_download_queue("job-429", ErrorClass::RateLimited, "HTTP 429");
        assert!(paused.paused);
        assert_eq!(paused.error_class.as_deref(), Some("rate_limited"));
        assert!(current_queue_pause_state().paused);

        let resumed = resume_download_queue();
        assert!(!resumed.paused);
        assert!(!current_queue_pause_state().paused);
    }

    #[test]
    fn auth_and_not_found_stop_without_retry() {
        let cfg = AutoRetryConfig::default();
        assert_eq!(
            evaluate_auto_retry(&cfg, "HTTP_401", "cookie expired", 0),
            AutoRetryAction::StopAndNotify {
                error_class: ErrorClass::Authentication,
                stop_reason: "authentication_required".to_owned(),
                pause_queue: false,
                requires_attention: true,
            }
        );
        assert_eq!(
            evaluate_auto_retry(&cfg, "HTTP_404", "tweet deleted", 0),
            AutoRetryAction::StopAndNotify {
                error_class: ErrorClass::NotFound,
                stop_reason: "not_found".to_owned(),
                pause_queue: false,
                requires_attention: true,
            }
        );
    }
}
