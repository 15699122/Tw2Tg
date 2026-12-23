mod execution;
mod helpers;
mod publication;

pub(crate) use execution::{
    ArchiveExecutionContext, ArchiveExecutionJob, SidecarArchiveResult, SidecarDownloadRequest,
};
#[allow(unused_imports)]
pub(crate) use helpers::{
    capture_completed_intent, merge_browser_relationships, upsert_browser_user,
};
pub use publication::PendingArchivePublication;

#[cfg(test)]
mod completion_tests {
    #[allow(unused_imports)]
    use super::execution::{collect_attempt_facts, execute_archive_context};
    #[allow(unused_imports)]
    use super::helpers::sample_completion_config;
    #[allow(unused_imports)]
    use super::publication::{
        AttemptArchiveFacts, normalize_archive_directory, verify_attempt_facts_staging,
    };
    #[allow(unused_imports)]
    use super::*;
    #[allow(unused_imports)]
    use crate::ArchiveTweetRequest;
    #[allow(unused_imports)]
    use crate::executor::{
        CancellationToken, JobExecution, JobExecutionError, JobExecutionResult, JobSnapshot,
    };
    #[allow(unused_imports)]
    use xarchive_sidecar_supervisor::SidecarSupervisor;
    #[allow(unused_imports)]
    use xarchive_storage::{ArchiveService, BatchOutputSettings, Database, FileStore};

    mod attempt_staging;
    mod completion_settings;
    mod writer_drain;
}
