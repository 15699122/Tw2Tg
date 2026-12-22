use sha2::{Digest, Sha256};
use std::fs;
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

use crate::{StorageError, UserProfileFile};

use std::sync::atomic::{AtomicU64, Ordering};

static DEDUP_TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// Outcome of attempting to replace a newly archived media file with a hard
/// link to an existing verified archive file sharing the same SHA-256 digest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DedupOutcome {
    /// Target path now shares the underlying file with the source path.
    HardLinked,
    /// Hard-link creation or atomic replacement failed (cross-volume, unsupported
    /// filesystem, NTFS link limit, busy handle, etc.); the independent copy at
    /// the target path was kept intact.
    FallbackCopy,
}

pub struct FileStore {
    archive_root: PathBuf,
    staging_root: PathBuf,
}

impl FileStore {
    pub fn new(root: impl Into<PathBuf>) -> Result<Self, StorageError> {
        let root = root.into();
        fs::create_dir_all(&root)?;
        Self::with_staging_root(root.clone(), root.join("_staging"))
    }

    pub fn with_staging_root(
        archive_root: impl Into<PathBuf>,
        staging_root: impl Into<PathBuf>,
    ) -> Result<Self, StorageError> {
        let archive_root = archive_root.into();
        let staging_root = staging_root.into();
        fs::create_dir_all(&archive_root)?;
        fs::create_dir_all(&staging_root)?;
        Ok(Self {
            archive_root,
            staging_root,
        })
    }

    pub fn archive_root(&self) -> &Path {
        &self.archive_root
    }

    pub fn staging_dir(&self, job_id: &str) -> Result<PathBuf, StorageError> {
        let path = self.safe_staging_child(job_id)?;
        fs::create_dir_all(&path)?;
        Ok(path)
    }

    /// Attempt-isolated staging directory for callers that already hold the
    /// attempt's authorization.
    ///
    /// Each archive attempt gets its own staging tree (`job_id/attempt-N`)
    /// so a stale worker can at most keep writing its own attempt directory
    /// and can never observe or mutate the directory of a newer attempt.
    /// Recovery reuses the recorded attempt's directory; only a retry that
    /// has revoked the old attempt's commit rights creates a new one. The
    /// legacy `job_id`-level `staging_dir` stays for pre-C1 callers and must
    /// not be used by the v2 pipeline.
    ///
    /// The directory is created when missing. Callers that must not silently
    /// reuse an existing attempt tree (in particular, creation of a fresh
    /// attempt staging area at claim time) must use
    /// [`Self::create_attempt_staging_dir`] instead.
    #[deprecated(
        since = "0.1.0",
        note = "use create_attempt_staging_dir for fresh attempt creation or existing_attempt_staging_dir for recovery; do not claim a fresh attempt through this helper"
    )]
    pub fn attempt_staging_dir(
        &self,
        job_id: &str,
        attempt_count: u32,
    ) -> Result<PathBuf, StorageError> {
        if attempt_count == 0 {
            return Err(StorageError::InvalidPath);
        }
        let job = self.safe_staging_child(job_id)?;
        fs::create_dir_all(&job)?;
        let name = format!("attempt-{attempt_count}");
        let path = Self::resolve_within(&job, Path::new(&name))?;
        if path != job.join(&name) {
            return Err(StorageError::InvalidPath);
        }
        fs::create_dir_all(&path)?;
        Ok(path)
    }

    /// Create an attempt-scoped staging tree only when it does not already
    /// exist. A retry must never reuse files left by an earlier invocation of
    /// the same durable attempt.
    pub fn create_attempt_staging_dir(
        &self,
        job_id: &str,
        attempt_count: u32,
    ) -> Result<PathBuf, StorageError> {
        let staging_metadata = fs::symlink_metadata(&self.staging_root)?;
        if !staging_metadata.is_dir() || is_reparse_point(&staging_metadata) {
            return Err(StorageError::InvalidPath);
        }
        let path = self.attempt_staging_path(job_id, attempt_count)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
            let metadata = fs::symlink_metadata(parent)?;
            if !metadata.is_dir() || is_reparse_point(&metadata) {
                return Err(StorageError::InvalidPath);
            }
        }
        match fs::create_dir(&path) {
            Ok(()) => Ok(path),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                Err(StorageError::Io(error))
            }
            Err(error) => Err(StorageError::Io(error)),
        }
    }

    /// Resolve an existing attempt staging directory without creating it.
    /// Recovery must not turn a missing payload into an apparently valid
    /// empty staging tree.
    pub fn existing_attempt_staging_dir(
        &self,
        job_id: &str,
        attempt_count: u32,
    ) -> Result<PathBuf, StorageError> {
        let path = self.attempt_staging_path(job_id, attempt_count)?;
        let staging_metadata = fs::symlink_metadata(&self.staging_root)?;
        if !staging_metadata.is_dir() || is_reparse_point(&staging_metadata) {
            return Err(StorageError::InvalidPath);
        }
        let job_directory = self.safe_staging_child(job_id)?;
        let job_metadata = fs::symlink_metadata(&job_directory)?;
        if !job_metadata.is_dir() || is_reparse_point(&job_metadata) {
            return Err(StorageError::InvalidPath);
        }
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.is_dir() && !is_reparse_point(&metadata) => Ok(path),
            Ok(_) => Err(StorageError::InvalidPath),
            Err(error) => Err(StorageError::Io(error)),
        }
    }

    /// Return whether an attempt directory exists without creating it. A
    /// missing job staging parent is an ordinary negative result, while
    /// malformed/reparse parents remain errors.
    pub fn recovery_attempt_directory_exists(
        &self,
        job_id: &str,
        attempt_count: u32,
    ) -> Result<bool, StorageError> {
        let path = self.attempt_staging_path(job_id, attempt_count)?;
        let job_directory = self.safe_staging_child(job_id)?;
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.is_dir() && !is_reparse_point(&metadata) => Ok(true),
            Ok(_) => Err(StorageError::InvalidPath),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                match fs::symlink_metadata(&job_directory) {
                    Err(parent_error) if parent_error.kind() == io::ErrorKind::NotFound => {
                        Ok(false)
                    }
                    Err(parent_error) => Err(StorageError::Io(parent_error)),
                    Ok(metadata) if metadata.is_dir() && !is_reparse_point(&metadata) => Ok(false),
                    Ok(_) => Err(StorageError::InvalidPath),
                }
            }
            Err(error) => Err(StorageError::Io(error)),
        }
    }

    fn attempt_staging_path(
        &self,
        job_id: &str,
        attempt_count: u32,
    ) -> Result<PathBuf, StorageError> {
        if attempt_count == 0 {
            return Err(StorageError::InvalidPath);
        }
        let job = self.safe_staging_child(job_id)?;
        let name = format!("attempt-{attempt_count}");
        let path = Self::resolve_within(&job, Path::new(&name))?;
        if path != job.join(&name) {
            return Err(StorageError::InvalidPath);
        }
        Ok(path)
    }

    pub fn rename_staged_directory(
        &self,
        job_id: &str,
        destination: impl AsRef<Path>,
    ) -> Result<PathBuf, StorageError> {
        self.commit_staging(job_id, destination)
    }

    /// Resolve an existing staging directory without creating it. Recovery must
    /// not turn a missing payload into an apparently valid empty staging tree.
    pub fn existing_staging_dir(&self, job_id: &str) -> Result<PathBuf, StorageError> {
        let path = self.safe_staging_child(job_id)?;
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.is_dir() && !is_reparse_point(&metadata) => Ok(path),
            Ok(_) => Err(StorageError::InvalidPath),
            Err(error) => Err(StorageError::Io(error)),
        }
    }

    /// Rename one already-validated regular file without replacing a target.
    pub fn rename_staged_file(
        &self,
        job_id: &str,
        source: &str,
        destination: &str,
    ) -> Result<(), StorageError> {
        let staging = self.existing_staging_dir(job_id)?;
        let source = Self::resolve_within(&staging, Path::new(source))?;
        let destination = Self::resolve_within(&staging, Path::new(destination))?;
        let source_metadata = fs::symlink_metadata(&source)?;
        if !source_metadata.file_type().is_file() || is_reparse_point(&source_metadata) {
            return Err(StorageError::InvalidPath);
        }
        match fs::symlink_metadata(&destination) {
            Ok(_) => {
                return Err(StorageError::Io(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "rename destination already exists",
                )));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(StorageError::Io(error)),
        }
        fs::rename(source, destination)?;
        Ok(())
    }

    /// Replay one whole v2 rename stage inside an attempt staging tree.
    ///
    /// `edges` and `identities` describe the same immutable plan in whole-phase
    /// order. Each pending edge moves with the platform atomic no-replace
    /// operation on Unix and fails closed elsewhere. Both the existing source
    /// and completed destination are checked against the recorded size/hash;
    /// missing files, links, I/O errors and identity conflicts fail closed.
    pub fn replay_attempt_rename_stage(
        &self,
        job_id: &str,
        attempt_count: u32,
        edges: &[crate::workflow_bridge::RenameEdge],
        identities: &[crate::ArchiveRenamePlan],
        temporary_stage: bool,
    ) -> Result<(), StorageError> {
        if edges.len() != identities.len() {
            return Err(StorageError::InvalidMetadata(
                "rename edge and identity counts differ".into(),
            ));
        }
        let staging = self.existing_attempt_staging_dir(job_id, attempt_count)?;
        for (edge, identity) in edges.iter().zip(identities) {
            let (source, destination) = if temporary_stage {
                edge.temporary_edge()
            } else {
                edge.final_edge()
            };
            let (expected_source, expected_destination) = if temporary_stage {
                (
                    Path::new(&identity.source_path),
                    Path::new(&identity.temporary_path),
                )
            } else {
                (
                    Path::new(&identity.temporary_path),
                    Path::new(&identity.final_path),
                )
            };
            if expected_source != source || expected_destination != destination {
                return Err(StorageError::InvalidMetadata(
                    "rename edge does not match its immutable identity plan".into(),
                ));
            }
            let source_path = Self::resolve_within(&staging, source)?;
            let destination_path = Self::resolve_within(&staging, destination)?;
            let source_exists =
                verified_regular_file(&source_path, identity.size_bytes, &identity.sha256)?;
            let destination_exists =
                verified_regular_file(&destination_path, identity.size_bytes, &identity.sha256)?;
            match (source_exists, destination_exists) {
                (true, false) => {
                    crate::workflow_bridge::move_no_replace(&source_path, &destination_path)?;
                }
                (false, true) => {}
                (true, true) => {
                    return Err(StorageError::Io(std::io::Error::new(
                        std::io::ErrorKind::AlreadyExists,
                        "rename destination already exists",
                    )));
                }
                (false, false) => return Err(StorageError::InvalidPath),
            }
        }
        Ok(())
    }

    pub fn recover_attempt_rename(
        &self,
        job_id: &str,
        attempt_count: u32,
        plan: &crate::ArchiveRenamePlan,
        temporary_stage: bool,
    ) -> Result<(), StorageError> {
        let staging = self.existing_attempt_staging_dir(job_id, attempt_count)?;
        let (source, destination) = if temporary_stage {
            (&plan.source_path, &plan.temporary_path)
        } else {
            (&plan.temporary_path, &plan.final_path)
        };
        self.recover_file_within(&staging, source, destination, plan.size_bytes, &plan.sha256)
    }

    fn recover_file_within(
        &self,
        root: &Path,
        source: &str,
        destination: &str,
        size: u64,
        sha: &str,
    ) -> Result<(), StorageError> {
        let source_path = Self::resolve_within(root, Path::new(source))?;
        let destination_path = Self::resolve_within(root, Path::new(destination))?;
        let source_exists = verified_regular_file(&source_path, size, sha)?;
        let destination_exists = verified_regular_file(&destination_path, size, sha)?;
        match (source_exists, destination_exists) {
            (true, false) => {
                crate::workflow_bridge::move_no_replace(&source_path, &destination_path)?;
                Ok(())
            }
            (false, true) => Ok(()),
            (true, true) => Err(StorageError::Io(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "both rename endpoints exist",
            ))),
            (false, false) => Err(StorageError::InvalidPath),
        }
    }

    pub fn write_attempt_json<T: serde::Serialize>(
        &self,
        job_id: &str,
        attempt: u32,
        relative: &str,
        value: &T,
    ) -> Result<PathBuf, StorageError> {
        let root = self.existing_attempt_staging_dir(job_id, attempt)?;
        self.write_file_within(&root, relative, &serde_json::to_vec_pretty(value)?)
    }

    pub fn write_attempt_text(
        &self,
        job_id: &str,
        attempt: u32,
        relative: &str,
        value: &str,
    ) -> Result<PathBuf, StorageError> {
        let root = self.existing_attempt_staging_dir(job_id, attempt)?;
        self.write_file_within(&root, relative, value.as_bytes())
    }

    /// Create a new file without following links or replacing an existing
    /// entry. A worker must not be able to overwrite a file after PREPARED.
    pub fn create_attempt_file(
        &self,
        job_id: &str,
        attempt: u32,
        relative: &str,
        contents: &[u8],
    ) -> Result<PathBuf, StorageError> {
        let root = self.existing_attempt_staging_dir(job_id, attempt)?;
        self.write_file_within(&root, relative, contents)
    }

    fn write_file_within(
        &self,
        root: &Path,
        relative: &str,
        contents: &[u8],
    ) -> Result<PathBuf, StorageError> {
        let path = Self::resolve_within(root, Path::new(relative))?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(0x0002_0000); // O_NOFOLLOW on Unix targets
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            options.custom_flags(0x0020_0000); // FILE_FLAG_OPEN_REPARSE_POINT
        }
        use std::io::Write as _;
        let mut file = options.open(&path)?;
        file.write_all(contents)?;
        file.sync_all()?;
        Ok(path)
    }

    pub fn commit_attempt_staging(
        &self,
        job_id: &str,
        attempt: u32,
        destination: impl AsRef<Path>,
    ) -> Result<PathBuf, StorageError> {
        let staging = self.existing_attempt_staging_dir(job_id, attempt)?;
        let destination = self.safe_child(destination.as_ref())?;
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        crate::workflow_bridge::move_no_replace(&staging, &destination)?;
        Ok(destination)
    }

    pub fn write_json<T: serde::Serialize>(
        &self,
        relative: impl AsRef<Path>,
        value: &T,
    ) -> Result<PathBuf, StorageError> {
        let path = self.safe_child(relative.as_ref())?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, serde_json::to_vec_pretty(value)?)?;
        Ok(path)
    }

    pub fn write_text(
        &self,
        relative: impl AsRef<Path>,
        content: &str,
    ) -> Result<PathBuf, StorageError> {
        let path = self.safe_child(relative.as_ref())?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, content)?;
        Ok(path)
    }

    /// Resolve the `profile.json` path inside the stable user directory.
    pub fn user_profile_path(&self, stable_directory_name: &str) -> Result<PathBuf, StorageError> {
        if stable_directory_name.trim().is_empty() {
            return Err(StorageError::InvalidMetadata(
                "stable directory name must not be empty".into(),
            ));
        }
        self.safe_child(
            &Path::new("Users")
                .join(stable_directory_name)
                .join("profile.json"),
        )
    }

    /// Write or refresh the portable `profile.json` in the user directory.
    pub fn write_user_profile(&self, profile: &UserProfileFile) -> Result<PathBuf, StorageError> {
        let path = self.user_profile_path(&profile.stable_directory_name)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, serde_json::to_vec_pretty(profile)?)?;
        Ok(path)
    }

    pub fn sha256(path: impl AsRef<Path>) -> Result<String, StorageError> {
        let mut file = fs::File::open(path)?;
        let mut hasher = Sha256::new();
        let mut buffer = [0_u8; 8192];
        loop {
            let read = file.read(&mut buffer)?;
            if read == 0 {
                break;
            }
            hasher.update(&buffer[..read]);
        }
        Ok(xarchive_core::encode_hex_lower(&hasher.finalize()))
    }

    pub fn commit_staging(
        &self,
        job_id: &str,
        destination: impl AsRef<Path>,
    ) -> Result<PathBuf, StorageError> {
        let staging = self.safe_staging_child(job_id)?;
        if !staging.is_dir() {
            return Err(StorageError::InvalidPath);
        }
        let destination = self.safe_child(destination.as_ref())?;
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        if destination.exists() {
            return Err(StorageError::Io(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "destination already exists",
            )));
        }
        fs::rename(&staging, &destination)?;
        Ok(destination)
    }

    pub fn commit_recovered_staging(
        &self,
        job_id: &str,
        destination: impl AsRef<Path>,
    ) -> Result<PathBuf, StorageError> {
        let staging = self.existing_staging_dir(job_id)?;
        let destination = self.safe_child(destination.as_ref())?;
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        match fs::symlink_metadata(&destination) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                fs::rename(staging, &destination)?;
                Ok(destination)
            }
            Ok(metadata) if metadata.is_dir() && !is_reparse_point(&metadata) => {
                Err(StorageError::Io(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "archive destination already exists",
                )))
            }
            Ok(_) => Err(StorageError::InvalidPath),
            Err(error) => Err(StorageError::Io(error)),
        }
    }

    /// Return whether a job's staging directory or final archive directory is
    /// present without creating either directory. Recovery must inspect the
    /// filesystem as-is; calling `staging_dir` would create a false positive.
    pub fn recovery_directory_exists(
        &self,
        job_id: &str,
        relative: impl AsRef<Path>,
    ) -> Result<bool, StorageError> {
        let relative = relative.as_ref();
        if relative == Path::new("_staging") {
            return Ok(self.safe_staging_child(job_id)?.is_dir());
        }
        Ok(self.safe_child(relative)?.is_dir())
    }

    /// Resolve a committed archive-relative path under the archive root.
    ///
    /// The batch dispatcher verifies that a committed archive directory and its
    /// recorded media files still exist before it skips an already-archived
    /// candidate. Rejecting absolute paths and `..` keeps a persisted
    /// `archive_directory` value from escaping the archive root.
    pub fn archive_path(&self, relative: impl AsRef<Path>) -> Result<PathBuf, StorageError> {
        self.safe_child(relative.as_ref())
    }

    /// Resolve a relative archive media path under `archive_root` without
    /// following symlinks or Windows reparse points. Returns `Ok(None)` if the
    /// path escapes the archive root or is invalid.
    pub fn resolve_archive_file_within(&self, relative: &Path) -> Result<PathBuf, StorageError> {
        let resolved = Self::resolve_within(&self.archive_root, relative)?;
        match fs::symlink_metadata(&resolved) {
            Ok(metadata) if metadata.is_file() && !is_reparse_point(&metadata) => {
                let canonical_root = fs::canonicalize(&self.archive_root)?;
                let canonical_file = fs::canonicalize(&resolved)?;
                if !canonical_file.starts_with(&canonical_root) {
                    return Err(StorageError::InvalidPath);
                }
                Ok(canonical_file)
            }
            Ok(_) => Err(StorageError::InvalidPath),
            Err(error) => Err(StorageError::Io(error)),
        }
    }

    /// Safely replace `target_rel` with a hard link to `source_rel` after
    /// verifying containment, non-reparse status, exact byte length, and exact
    /// SHA-256 digest.
    ///
    /// Hard-link or atomic-replace failures degrade silently to
    /// [`DedupOutcome::FallbackCopy`] so the caller keeps the independent copy
    /// without interrupting the archival pipeline.
    pub fn deduplicate_file_with_hard_link(
        &self,
        source_rel: &Path,
        target_rel: &Path,
        expected_size: u64,
        expected_sha256: &str,
    ) -> Result<DedupOutcome, StorageError> {
        let source = self.resolve_archive_file_within(source_rel)?;
        let target = self.resolve_archive_file_within(target_rel)?;
        if source == target {
            return Err(StorageError::InvalidPath);
        }
        let source_meta = fs::symlink_metadata(&source)?;
        if !source_meta.file_type().is_file() || is_reparse_point(&source_meta) {
            return Err(StorageError::InvalidPath);
        }
        if source_meta.len() != expected_size || Self::sha256(&source)? != expected_sha256 {
            return Err(StorageError::InvalidMetadata(
                "dedup source file size or hash mismatch".into(),
            ));
        }
        let Some(parent) = target.parent() else {
            return Err(StorageError::InvalidPath);
        };
        let seq = DEDUP_TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let temp_path = parent.join(format!(".dedup-{}-{seq}.tmp", std::process::id()));
        if fs::hard_link(&source, &temp_path).is_err() {
            let _ = fs::remove_file(&temp_path);
            return Ok(DedupOutcome::FallbackCopy);
        }
        match fs::rename(&temp_path, &target) {
            Ok(()) => Ok(DedupOutcome::HardLinked),
            Err(_) => {
                let _ = fs::remove_file(&temp_path);
                Ok(DedupOutcome::FallbackCopy)
            }
        }
    }

    /// Resolve a relative path under `root` and refuse any intermediate link.
    ///
    /// Lexical checks alone are not enough: an intermediate directory can be a
    /// symlink (or a Windows reparse point / junction) that points outside the
    /// root, so every existing component below the root is inspected.
    ///
    /// `pub(crate)` so `build_archive_metadata` applies the same containment
    /// contract when it resolves sidecar file paths under staging (WQ-ENG-03).
    pub(crate) fn resolve_within(root: &Path, relative: &Path) -> Result<PathBuf, StorageError> {
        if relative.is_absolute()
            || relative.components().any(|component| {
                matches!(
                    component,
                    Component::ParentDir | Component::RootDir | Component::Prefix(_)
                )
            })
        {
            return Err(StorageError::InvalidPath);
        }
        let mut current = root.to_path_buf();
        for component in relative.components() {
            current.push(component);
            // A component that already exists as a link escapes the root, so
            // reject it. A missing component is fine: the caller creates it.
            match fs::symlink_metadata(&current) {
                Ok(metadata) => {
                    if is_reparse_point(&metadata) {
                        return Err(StorageError::InvalidPath);
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => break,
                Err(error) => return Err(StorageError::Io(error)),
            }
        }
        Ok(root.join(relative))
    }

    fn safe_child(&self, relative: &Path) -> Result<PathBuf, StorageError> {
        Self::resolve_within(&self.archive_root, relative)
    }

    fn safe_staging_child(&self, job_id: &str) -> Result<PathBuf, StorageError> {
        // Staging directories are keyed by a single opaque job ID, not by a
        // caller-supplied relative path. Keep that boundary explicit on every
        // platform before adapting the name to the host filesystem.
        if job_id.is_empty() || job_id.contains('/') || job_id.contains('\\') {
            return Err(StorageError::InvalidPath);
        }
        let relative = Path::new(job_id);
        if relative.components().count() != 1
            || relative
                .components()
                .any(|component| !matches!(component, Component::Normal(_)))
        {
            return Err(StorageError::InvalidPath);
        }

        #[cfg(windows)]
        let component = windows_safe_component(job_id);
        #[cfg(not(windows))]
        let component = job_id.to_owned();

        // ENG-03: also refuse an existing intermediate link between the staging
        // root and the job directory, so a redirected `staging_root` cannot move
        // job data outside the archive tree.
        Self::resolve_within(&self.staging_root, Path::new(&component))
    }
}

fn verified_regular_file(path: &Path, size_bytes: u64, sha256: &str) -> Result<bool, StorageError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => {
            if !metadata.file_type().is_file() || is_reparse_point(&metadata) {
                return Err(StorageError::InvalidPath);
            }
            if metadata.len() != size_bytes || FileStore::sha256(path)? != sha256 {
                return Err(StorageError::InvalidMetadata(
                    "recovery file size or hash mismatch".into(),
                ));
            }
            Ok(true)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(StorageError::Io(error)),
    }
}

/// Map opaque staging IDs to valid Windows filename components. Percent is
/// escaped too, making the mapping unambiguous while leaving ordinary IDs
/// unchanged. Persisted job IDs and archive metadata retain their original
/// value; only the staging path uses this representation.
#[cfg(windows)]
fn windows_safe_component(value: &str) -> String {
    let trailing_start = value.trim_end_matches([' ', '.']).len();
    let base = value
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end_matches([' ', '.']);
    let reserved_device_name = matches!(
        base.to_ascii_uppercase().as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    );

    let mut encoded = String::with_capacity(value.len());
    for (index, character) in value.char_indices() {
        let invalid = character.is_ascii()
            && (character <= '\u{1f}'
                || matches!(
                    character,
                    '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'
                )
                || character == '%');
        let trailing_dot_or_space = index >= trailing_start && matches!(character, '.' | ' ');
        let reserved_prefix = reserved_device_name && index == 0;
        if invalid || trailing_dot_or_space || reserved_prefix {
            for byte in character.to_string().bytes() {
                use std::fmt::Write as _;
                write!(&mut encoded, "%{byte:02X}").expect("writing to String cannot fail");
            }
        } else {
            encoded.push(character);
        }
    }
    encoded
}

#[cfg(unix)]
pub(crate) fn is_reparse_point(metadata: &fs::Metadata) -> bool {
    metadata.file_type().is_symlink()
}

#[cfg(windows)]
pub(crate) fn is_reparse_point(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;

    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
    metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(not(any(unix, windows)))]
pub(crate) fn is_reparse_point(metadata: &fs::Metadata) -> bool {
    metadata.file_type().is_symlink()
}

#[cfg(test)]
mod tests {
    use super::*;

    mod path_safety;
    mod try_staging;

    fn temp_root(label: &str) -> PathBuf {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|value| value.as_nanos())
            .unwrap_or_default();
        let root = std::env::temp_dir().join(format!(
            "xarchive-file-store-{label}-{}-{unique}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("temp root");
        root
    }
}
