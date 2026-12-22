use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use firehazard::{access, handle, job, process};

use super::spawn_and_drain::windows_command_line;
use super::{WindowsWriterIdentity, WindowsWriterJob};

impl WindowsWriterJob {
    /// Persist the exact identity before creating any process domain.
    /// A partial record is retained and fails closed during recovery.
    pub fn create_recorded(
        record_root: &Path,
        identity: WindowsWriterIdentity,
    ) -> io::Result<Self> {
        use std::os::windows::fs::OpenOptionsExt;
        let _root_pin = crate::windows_filesystem::PinnedPath::directory(record_root, true)?;
        let path = identity.record_path(record_root);
        let mut record = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .share_mode(0)
            .custom_flags(0x8000_0000)
            .open(&path)?;
        record.write_all(&identity.record_bytes())?;
        record.sync_all()?;
        drop(record);
        let mut owner = Self::create(identity)?;
        owner.recorded = true;
        owner.record_root = Some(record_root.to_path_buf());
        Ok(owner)
    }

    /// Open only the job named by a matching, complete record. An absent job
    /// is a refusal: it does not prove the writer process tree has drained.
    pub fn open_recorded(record_root: &Path, identity: WindowsWriterIdentity) -> io::Result<Self> {
        let _root_pin = crate::windows_filesystem::PinnedPath::directory(record_root, false)?;
        let pin = crate::windows_filesystem::PinnedPath::media(&identity.record_path(record_root))?;
        let mut bytes = Vec::new();
        pin.file().take(1025).read_to_end(&mut bytes)?;
        if bytes != identity.record_bytes() {
            return Err(io::Error::other("invalid Windows writer record"));
        }
        let mut owner = Self::open(identity)?.ok_or_else(|| {
            io::Error::other("recorded writer job is absent; drain cannot be proven")
        })?;
        owner.record_root = Some(record_root.to_path_buf());
        Ok(owner)
    }

    /// Refuse to adopt a job that already exists under this attempt identity.
    pub(super) fn create(identity: WindowsWriterIdentity) -> io::Result<Self> {
        let name = identity.object_name();
        let job = job::create_job_object_w(None, name.as_ucstr()).map_err(io::Error::from)?;
        // CreateJobObjectW reports a successful open of an existing name
        // through the thread's last-error value.
        if u32::from(firehazard::Error::get_last()) == 183 {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "writer job already exists",
            ));
        }
        let mut limits = job::object::ExtendedLimitInformation::default();
        limits.basic_limit_information.limit_flags = job::object::limit::KILL_ON_JOB_CLOSE;
        job::set_information_job_object(&job, limits).map_err(io::Error::from)?;
        Ok(Self {
            job,
            identity,
            admission_closed: false,
            keeper_started: false,
            recorded: false,
            record_root: None,
            writer_started: false,
            drained: false,
            iocp: None,
            keeper: None,
            keeper_executable: None,
            writer: None,
            production_registration: None,
        })
    }

    /// Reopen the exact job after the previous owner has exited.
    pub(super) fn open(identity: WindowsWriterIdentity) -> io::Result<Option<Self>> {
        let name = identity.object_name();
        match job::open_job_object_w(access::GENERIC_ALL, false, name.as_ucstr()) {
            Ok(job) => Ok(Some(Self {
                job,
                identity,
                admission_closed: true,
                keeper_started: true,
                recorded: true,
                record_root: None,
                writer_started: false,
                drained: false,
                iocp: None,
                keeper: None,
                keeper_executable: None,
                writer: None,
                production_registration: None,
            })),
            Err(error) if u32::from(error) == 2 => Ok(None),
            Err(error) => Err(io::Error::from(error)),
        }
    }

    pub fn identity(&self) -> &WindowsWriterIdentity {
        &self.identity
    }

    pub(crate) fn matches_unstarted_recorded(&self, attempt: &crate::AttemptIdentity) -> bool {
        self.recorded
            && !self.admission_closed
            && !self.keeper_started
            && self.production_registration.is_none()
            && &self.identity.attempt == attempt
    }

    pub(crate) fn writer_role(&self) -> &'static str {
        self.identity.role
    }

    pub(crate) fn register_production(
        &mut self,
        state: std::sync::Arc<std::sync::Mutex<crate::writer_lifecycle::ProductionWriters>>,
        role: String,
    ) {
        self.production_registration = Some((state, role));
    }

    /// Override the keeper executable path (used by test binaries whose
    /// `current_exe()` is the test runner rather than `xarchive-desktop.exe`).
    pub fn with_keeper_executable(mut self, executable: PathBuf) -> Self {
        self.keeper_executable = Some(executable);
        self
    }

    /// Start the keeper mode of the current Desktop executable.
    pub fn start_desktop_keeper(&mut self) -> io::Result<()> {
        self.start_keeper_under_admission(|job| {
            let executable = match job.keeper_executable.clone() {
                Some(executable) => executable,
                None => std::env::current_exe()?,
            };
            job.keeper = Some(job.start_keeper(&executable, &["--xarchive-writer-keeper"])?);
            Ok(())
        })
    }

    pub(super) fn start_keeper_under_admission(
        &mut self,
        start: impl FnOnce(&mut Self) -> io::Result<()>,
    ) -> io::Result<()> {
        let (state, _) = self
            .production_registration
            .as_ref()
            .ok_or_else(|| io::Error::other("writer is not registered"))?;
        let state = state.clone();
        // Linearize keeper creation with closing the shared admission gate.
        let admission = state
            .lock()
            .map_err(|_| io::Error::other("writer registry poisoned"))?;
        if admission.closed {
            return Err(io::Error::other("writer admission closed"));
        }
        let result = start(self);
        drop(admission);
        result
    }

    /// Start a keeper atomically inside the job with an inherited handle to it.
    /// The caller must retain this process and only launch a writer once it is
    /// running. Failure to reopen the name is never evidence of a drain.
    pub(super) fn start_keeper(
        &mut self,
        executable: &Path,
        args: &[&str],
    ) -> io::Result<process::Information> {
        if self.admission_closed || self.keeper_started || !executable.is_absolute() {
            return Err(io::Error::other(
                "keeper admission closed or invalid executable",
            ));
        }
        self.keeper_started = true;
        use std::os::windows::ffi::OsStrExt;
        let executable_name = widestring::U16CString::from_vec(
            executable.as_os_str().encode_wide().collect::<Vec<_>>(),
        )
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NUL in executable"))?;
        let inheritable =
            handle::duplicate_handle_local_same_access(&self.job, true).map_err(io::Error::from)?;
        let inherited = [handle::Borrowed::from(&inheritable)];
        let jobs = [job::Handle::from(&self.job)];
        let attributes = [
            process::ThreadAttributeRef::job_list(&jobs),
            process::ThreadAttributeRef::handle_list(&inherited),
        ];
        let list = process::ThreadAttributeList::try_from(attributes.as_slice())
            .map_err(io::Error::from)?;
        let startup = process::StartupInfoExW {
            attribute_list: Some(list),
            ..Default::default()
        };
        let mut command = windows_command_line(executable, args)?;
        process::create_process_w(
            executable_name.as_ucstr(),
            Some(&mut command),
            None,
            None,
            true,
            process::EXTENDED_STARTUPINFO_PRESENT | process::CREATE_NO_WINDOW,
            process::environment::Inherit,
            (),
            &startup,
        )
        .map_err(io::Error::from)
    }

    #[cfg(test)]
    pub(super) fn spawn_test_writer(
        &self,
        executable: &Path,
        args: &[&str],
    ) -> io::Result<process::Information> {
        use std::os::windows::ffi::OsStrExt;
        let executable_name = widestring::U16CString::from_vec(
            executable.as_os_str().encode_wide().collect::<Vec<_>>(),
        )
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NUL in executable"))?;
        let jobs = [job::Handle::from(&self.job)];
        let attributes = [process::ThreadAttributeRef::job_list(&jobs)];
        let list = process::ThreadAttributeList::try_from(attributes.as_slice())
            .map_err(io::Error::from)?;
        let startup = process::StartupInfoExW {
            attribute_list: Some(list),
            ..Default::default()
        };
        let mut command = windows_command_line(executable, args)?;
        process::create_process_w(
            executable_name.as_ucstr(),
            Some(&mut command),
            None,
            None,
            false,
            process::EXTENDED_STARTUPINFO_PRESENT | process::CREATE_NO_WINDOW,
            process::environment::Inherit,
            (),
            &startup,
        )
        .map_err(io::Error::from)
    }
}
