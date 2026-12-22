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
//! * all schema v2..=4 jobs use `InternalRenameV2`.

#[cfg(windows)]
use std::path::PathBuf;

use super::super::{
    ArchiveJobRequest, ExecutorError, ExecutorEvent, JobExecutionResult, JobSnapshot, SubmitResult,
};
use super::{JobExecutor, JobExecutorHandle};

mod persisted;
mod recovery;
mod scheduling;
#[cfg(test)]
mod tests;

#[cfg(test)]
pub use scheduling::{AutoRetryAction, evaluate_auto_retry, pause_download_queue};
pub use scheduling::{QueuePauseState, current_queue_pause_state, resume_download_queue};

#[derive(Clone)]
pub struct ArchiveApplicationService {
    pub(in crate::executor) executor: JobExecutorHandle,
    #[cfg(windows)]
    pub(in crate::executor) archive_root: Option<PathBuf>,
}

impl ArchiveApplicationService {
    pub fn new(executor: &JobExecutor) -> Self {
        Self {
            executor: executor.handle(),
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
}
