//! Attempt-bound Windows Job Object ownership.
//!
//! A keeper inherits a Job Object handle before writers can start. It keeps
//! the name discoverable after its creator exits. An absent name never proves
//! drain: the keeper itself may have died. Recovery must hold its session
//! scopes and prove that every descendant has exited; zero active processes
//! alone cannot mint drain evidence. This is a trusted-same-user boundary;
//! writer registration exists, but production drain and recovery remain gated.

use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

use firehazard::{job, process};
use sha2::{Digest, Sha256};

mod job_lifecycle;
mod spawn_and_drain;
#[cfg(test)]
mod tests;

/// The durable identity of one attempt's writer role.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WindowsWriterIdentity {
    workspace: PathBuf,
    attempt: crate::AttemptIdentity,
    role: &'static str,
}

impl WindowsWriterIdentity {
    pub fn new(
        workspace: &Path,
        attempt: &crate::AttemptIdentity,
        role: &'static str,
    ) -> io::Result<Self> {
        if !workspace.is_absolute()
            || workspace
                .components()
                .any(|part| matches!(part, Component::ParentDir))
            || workspace.to_str().is_none()
            || !matches!(role, "sidecar" | "aria2-0" | "aria2-1")
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid Windows writer identity",
            ));
        }
        // Keep the workspace pinned while resolving its filesystem name, so
        // recovery derives the same identity from case and existing 8.3 aliases.
        // The pin also rejects reparse-point traversal before canonicalization.
        let _workspace_pin = crate::windows_filesystem::PinnedPath::directory(workspace, false)?;
        let workspace = workspace.canonicalize()?;
        if workspace.to_str().is_none() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "non-Unicode canonical workspace",
            ));
        }
        Ok(Self {
            workspace,
            attempt: attempt.clone(),
            role,
        })
    }

    fn object_name(&self) -> widestring::U16CString {
        let mut hash = Sha256::new();
        for value in [
            self.workspace
                .to_str()
                .expect("validated workspace")
                .as_bytes(),
            self.attempt.job_id().as_bytes(),
            &self.attempt.attempt().to_le_bytes(),
            self.role.as_bytes(),
        ] {
            hash.update((value.len() as u64).to_le_bytes());
            hash.update(value);
        }
        let digest: String = hash
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        widestring::U16CString::from_str(format!("Global\\XArchive-writer-{digest}"))
            .expect("generated name has no NUL")
    }
    fn record_bytes(&self) -> Vec<u8> {
        format!(
            "xarchive-writer-job-v1\n{}\n",
            self.object_name().to_string_lossy()
        )
        .into_bytes()
    }

    fn record_path(&self, root: &Path) -> PathBuf {
        let name = self.object_name().to_string_lossy();
        root.join(format!(
            "{}.record",
            name.strip_prefix("Global\\")
                .expect("generated global job name")
        ))
    }
}

/// A Windows pipe whose closed writer is exposed as normal end-of-file.
pub struct WindowsPipeReader(firehazard::io::ReadPipe);

impl Read for WindowsPipeReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        match self.0.read(buffer) {
            Err(error) if error.raw_os_error() == Some(109) => Ok(0), // ERROR_BROKEN_PIPE
            result => result,
        }
    }
}

/// Private adapter-minted proof that the complete fixed writer-role set for an
/// attempt has been recovered and drained.
#[derive(Debug)]
pub struct VerifiedAttemptDrain {
    identity: crate::AttemptIdentity,
    workspace: PathBuf,
    operation: std::sync::Arc<()>,
    roles: [&'static str; 3],
    _private: (),
}

/// Opaque, session-derived identity for one controlled recovery drain over the
/// production writer-role set. It cannot be constructed by Desktop callers.
#[derive(Debug)]
pub struct RecoveryDrainBinding {
    identity: crate::AttemptIdentity,
    workspace: PathBuf,
    operation: std::sync::Arc<()>,
    roles: [&'static str; 3],
}

impl RecoveryDrainBinding {
    pub(crate) fn for_session<C: crate::coordination::Coordinator>(
        session: &crate::ExecutionSession<'_, C>,
        workspace: &Path,
    ) -> Self {
        Self {
            identity: session.attempt().clone(),
            workspace: workspace.to_path_buf(),
            operation: session.publication_source.clone(),
            roles: ["sidecar", "aria2-0", "aria2-1"],
        }
    }
}

impl VerifiedAttemptDrain {
    pub fn identity(&self) -> &crate::AttemptIdentity {
        &self.identity
    }

    pub fn workspace(&self) -> &Path {
        &self.workspace
    }

    pub(crate) fn matches_binding(&self, binding: &RecoveryDrainBinding) -> bool {
        self.identity == binding.identity
            && self.workspace == binding.workspace
            && std::sync::Arc::ptr_eq(&self.operation, &binding.operation)
            && self.roles == binding.roles
    }
}

/// A uniquely created or recovered Job Object.
pub struct WindowsWriterJob {
    job: job::OwnedHandle,
    identity: WindowsWriterIdentity,
    admission_closed: bool,
    keeper_started: bool,
    recorded: bool,
    record_root: Option<PathBuf>,
    writer_started: bool,
    drained: bool,
    iocp: Option<xarchive_win_job_iocp::JobCompletionPort>,
    keeper: Option<process::Information>,
    keeper_executable: Option<PathBuf>,
    writer: Option<process::Information>,
    production_registration: Option<(
        std::sync::Arc<std::sync::Mutex<crate::writer_lifecycle::ProductionWriters>>,
        String,
    )>,
}

/// Lightweight anonymous `KILL_ON_JOB_CLOSE` Job Object for non-publication
/// child trees (e.g. account discovery or manual sidecar sessions) so
/// abnormal Desktop exit reclaims the full descendant tree.
pub struct AnonymousProcessJob(job::OwnedHandle);

impl AnonymousProcessJob {
    pub fn create_kill_on_close() -> io::Result<Self> {
        let job = job::create_job_object_w(None, None::<&str>).map_err(io::Error::from)?;
        let mut limits = job::object::ExtendedLimitInformation::default();
        limits.basic_limit_information.limit_flags = job::object::limit::KILL_ON_JOB_CLOSE;
        job::set_information_job_object(&job, limits).map_err(io::Error::from)?;
        Ok(Self(job))
    }

    pub fn assign_pid(&self, pid: u32) -> io::Result<()> {
        xarchive_win_job_iocp::assign_pid_to_job(&self.0, pid)
    }

    pub fn terminate(&self) -> io::Result<()> {
        job::terminate_job_object(&self.0, 1).map_err(io::Error::from)
    }
}
