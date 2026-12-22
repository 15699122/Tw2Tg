use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use firehazard::{handle, job, process};

use super::{
    RecoveryDrainBinding, VerifiedAttemptDrain, WindowsPipeReader, WindowsWriterIdentity,
    WindowsWriterJob,
};

struct PreparedWriterSpawn {
    executable_name: widestring::U16CString,
    env: Vec<u16>,
    command: Vec<u16>,
    state: std::sync::Arc<std::sync::Mutex<crate::writer_lifecycle::ProductionWriters>>,
}

impl WindowsWriterJob {
    fn prepare_writer_spawn(
        &self,
        executable: &Path,
        args: &[&str],
        set: &[(String, String)],
        remove: &[String],
    ) -> io::Result<PreparedWriterSpawn> {
        use std::os::windows::ffi::OsStrExt;
        if self.admission_closed
            || self.writer_started
            || !executable.is_absolute()
            || args
                .iter()
                .any(|arg| arg.encode_utf16().any(|unit| unit == 0))
        {
            return Err(io::Error::other(
                "writer admission closed or invalid command",
            ));
        }
        let keeper = self
            .keeper
            .as_ref()
            .ok_or_else(|| io::Error::other("keeper not started"))?;
        if !process::is_process_running(&keeper.process) {
            return Err(io::Error::other("keeper is not running"));
        }
        let (state, _) = self
            .production_registration
            .as_ref()
            .ok_or_else(|| io::Error::other("writer is not registered"))?;
        let state = state.clone();
        let executable_name = widestring::U16CString::from_vec(
            executable.as_os_str().encode_wide().collect::<Vec<_>>(),
        )
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NUL in executable"))?;
        let env = windows_environment(set, remove)?;
        let command = windows_command_line(executable, args)?;
        Ok(PreparedWriterSpawn {
            executable_name,
            env,
            command,
            state,
        })
    }

    /// Launch one registered writer without inherited pipes, atomically
    /// assigned to this job with console output suppressed.
    pub fn spawn_silent_with_environment(
        &mut self,
        executable: &Path,
        args: &[&str],
        set: &[(String, String)],
        remove: &[String],
    ) -> io::Result<()> {
        let mut prepared = self.prepare_writer_spawn(executable, args, set, remove)?;
        let admission = prepared
            .state
            .lock()
            .map_err(|_| io::Error::other("writer registry poisoned"))?;
        if admission.closed {
            return Err(io::Error::other("writer admission closed"));
        }
        let jobs = [job::Handle::from(&self.job)];
        let attributes = [process::ThreadAttributeRef::job_list(&jobs)];
        let list = process::ThreadAttributeList::try_from(attributes.as_slice())
            .map_err(io::Error::from)?;
        let startup = process::StartupInfoExW {
            attribute_list: Some(list),
            ..Default::default()
        };
        let writer = process::create_process_w(
            prepared.executable_name.as_ucstr(),
            Some(&mut prepared.command),
            None,
            None,
            false,
            process::EXTENDED_STARTUPINFO_PRESENT
                | process::CREATE_NO_WINDOW
                | process::CREATE_UNICODE_ENVIRONMENT,
            prepared.env.as_slice(),
            (),
            &startup,
        )
        .map_err(io::Error::from)?;
        self.writer = Some(writer);
        self.writer_started = true;
        drop(admission);
        drop(startup);
        Ok(())
    }

    /// Launch one registered writer with only its standard handles inherited.
    /// Admission is held closed to concurrent publication while CreateProcess
    /// atomically assigns the writer to this job.
    pub fn spawn_piped_with_environment(
        &mut self,
        executable: &Path,
        args: &[&str],
        set: &[(String, String)],
        remove: &[String],
    ) -> io::Result<(
        firehazard::io::WritePipe,
        WindowsPipeReader,
        WindowsPipeReader,
    )> {
        let mut prepared = self.prepare_writer_spawn(executable, args, set, remove)?;
        let admission = prepared
            .state
            .lock()
            .map_err(|_| io::Error::other("writer registry poisoned"))?;
        if admission.closed {
            return Err(io::Error::other("writer admission closed"));
        }
        let attrs = firehazard::security::Attributes::new(None, true);
        let (child_stdin, parent_stdin) =
            firehazard::io::create_pipe(Some(&attrs), 0).map_err(io::Error::from)?;
        let (parent_stdout, child_stdout) =
            firehazard::io::create_pipe(Some(&attrs), 0).map_err(io::Error::from)?;
        let (parent_stderr, child_stderr) =
            firehazard::io::create_pipe(Some(&attrs), 0).map_err(io::Error::from)?;
        let handles = [
            handle::Borrowed::from(&child_stdin),
            handle::Borrowed::from(&child_stdout),
            handle::Borrowed::from(&child_stderr),
        ];
        let jobs = [job::Handle::from(&self.job)];
        let attributes = [
            process::ThreadAttributeRef::job_list(&jobs),
            process::ThreadAttributeRef::handle_list(&handles),
        ];
        let list = process::ThreadAttributeList::try_from(attributes.as_slice())
            .map_err(io::Error::from)?;
        let mut startup = process::StartupInfoExW {
            attribute_list: Some(list),
            ..Default::default()
        };
        startup.startup_info.flags = 0x0000_0100; // STARTF_USESTDHANDLES
        startup.startup_info.std_input = Some(firehazard::io::ReadHandle::from(&child_stdin));
        startup.startup_info.std_output = Some(firehazard::io::WriteHandle::from(&child_stdout));
        startup.startup_info.std_error = Some(firehazard::io::WriteHandle::from(&child_stderr));
        let writer = process::create_process_w(
            prepared.executable_name.as_ucstr(),
            Some(&mut prepared.command),
            None,
            None,
            true,
            process::EXTENDED_STARTUPINFO_PRESENT
                | process::CREATE_NO_WINDOW
                | process::CREATE_UNICODE_ENVIRONMENT,
            prepared.env.as_slice(),
            (),
            &startup,
        )
        .map_err(io::Error::from)?;
        self.writer = Some(writer);
        self.writer_started = true;
        drop(admission);
        drop(startup);
        drop((child_stdin, child_stdout, child_stderr));
        Ok((
            parent_stdin,
            WindowsPipeReader(parent_stdout),
            WindowsPipeReader(parent_stderr),
        ))
    }

    pub fn poll_writer_exit(&self) -> io::Result<Option<std::process::ExitStatus>> {
        use std::os::windows::process::ExitStatusExt;
        let writer = self
            .writer
            .as_ref()
            .ok_or_else(|| io::Error::other("no owned writer"))?;
        if process::is_process_running(&writer.process) {
            return Ok(None);
        }
        let code = process::get_exit_code_process(&writer.process).map_err(io::Error::from)?;
        if code == 259 {
            return Err(io::Error::other("writer exit state is ambiguous"));
        }
        Ok(Some(std::process::ExitStatus::from_raw(code)))
    }

    fn remove_record_after_drain(&mut self) -> io::Result<()> {
        if let Some(record_root) = self.record_root.take() {
            match std::fs::remove_file(self.identity.record_path(&record_root)) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    fn mark_registered_drained(&mut self) -> io::Result<()> {
        if let Some((state, role)) = &self.production_registration {
            let mut writers = state
                .lock()
                .map_err(|_| io::Error::other("writer registry poisoned"))?;
            writers.mark_drained(role).map_err(|error| {
                io::Error::other(format!("writer drain registration rejected: {error:?}"))
            })?;
        }
        Ok(())
    }

    /// Terminate the job, wait for kernel IOCP `JOB_OBJECT_MSG_ACTIVE_PROCESS_ZERO`,
    /// verify empty process-id list and owned handles, and mark registered role drained.
    pub fn stop_and_drain(&mut self, timeout: Duration) -> io::Result<()> {
        self.admission_closed = true;
        if self.drained {
            return Ok(());
        }
        let deadline = Instant::now()
            .checked_add(timeout)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid drain timeout"))?;
        let initial: job::object::BasicAccountingInformation =
            job::query_information_job_object(&self.job).map_err(io::Error::from)?;
        if !self.writer_started
            && self.keeper.is_none()
            && initial.total_processes == 0
            && initial.active_processes == 0
        {
            job::terminate_job_object(&self.job, 1).map_err(io::Error::from)?;
            let verified: job::object::BasicAccountingInformation =
                job::query_information_job_object(&self.job).map_err(io::Error::from)?;
            if verified.total_processes != 0 || verified.active_processes != 0 {
                return Err(io::Error::other(
                    "unexpected process observed in unstarted writer job",
                ));
            }
            self.drained = true;
            self.remove_record_after_drain()?;
            self.mark_registered_drained()?;
            return Ok(());
        }
        if self.iocp.is_none() {
            self.iocp = Some(xarchive_win_job_iocp::JobCompletionPort::attach(&self.job)?);
        }
        job::terminate_job_object(&self.job, 1).map_err(io::Error::from)?;
        let remaining = deadline.saturating_duration_since(Instant::now());
        self.iocp
            .as_ref()
            .expect("completion port attached before terminate")
            .wait_active_process_zero(remaining)?;
        loop {
            let accounting: job::object::BasicAccountingInformation =
                job::query_information_job_object(&self.job).map_err(io::Error::from)?;
            let pids: job::object::BasicProcessIdList =
                job::query_information_job_object(&self.job).map_err(io::Error::from)?;
            let owned_processes_exited =
                [&self.writer, &self.keeper]
                    .into_iter()
                    .flatten()
                    .all(|child| {
                        !process::is_process_running(&child.process)
                            && process::get_exit_code_process(&child.process)
                                .is_ok_and(|code| code != 259)
                    });
            if accounting.active_processes == 0
                && pids.number_of_assigned_processes == 0
                && pids.process_id_list.is_empty()
                && owned_processes_exited
            {
                self.drained = true;
                self.remove_record_after_drain()?;
                self.mark_registered_drained()?;
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "writer job drain timed out",
                ));
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Recover all fixed production writer roles, minting drain proof only after
    /// each recorded Job Object is reopened and drained via IOCP.
    pub fn recover_production_attempt(
        record_root: &Path,
        binding: RecoveryDrainBinding,
        timeout: Duration,
    ) -> io::Result<crate::writer_lifecycle::VerifiedRecoveryDrain> {
        for role in binding.roles {
            let identity = WindowsWriterIdentity::new(&binding.workspace, &binding.identity, role)?;
            match Self::open_recorded(record_root, identity) {
                Ok(mut job) => job.stop_and_drain(timeout)?,
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error),
            }
        }
        Ok(
            crate::writer_lifecycle::VerifiedRecoveryDrain::from_windows(VerifiedAttemptDrain {
                identity: binding.identity,
                workspace: binding.workspace,
                operation: binding.operation,
                roles: binding.roles,
                _private: (),
            }),
        )
    }
}

pub(super) fn windows_command_line(executable: &Path, args: &[&str]) -> io::Result<Vec<u16>> {
    use std::os::windows::ffi::OsStrExt;
    let mut line = Vec::new();
    for argument in std::iter::once(executable.as_os_str().encode_wide().collect::<Vec<_>>()).chain(
        args.iter()
            .map(|arg| arg.encode_utf16().collect::<Vec<_>>()),
    ) {
        if argument.contains(&0) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "NUL in command line",
            ));
        }
        if !line.is_empty() {
            line.push(b' ' as u16);
        }
        line.push(b'"' as u16);
        let mut slashes = 0;
        for unit in argument {
            if unit == b'\\' as u16 {
                slashes += 1;
                continue;
            }
            if unit == b'"' as u16 {
                line.extend(std::iter::repeat_n(b'\\' as u16, slashes * 2 + 1));
            } else {
                line.extend(std::iter::repeat_n(b'\\' as u16, slashes));
            }
            slashes = 0;
            line.push(unit);
        }
        line.extend(std::iter::repeat_n(b'\\' as u16, slashes * 2));
        line.push(b'"' as u16);
    }
    line.push(0);
    Ok(line)
}

pub(super) fn windows_environment(
    set: &[(String, String)],
    remove: &[String],
) -> io::Result<Vec<u16>> {
    use std::os::windows::ffi::OsStrExt;
    if set
        .iter()
        .any(|(key, value)| key.is_empty() || key.contains(['=', '\0']) || value.contains('\0'))
        || remove
            .iter()
            .any(|key| key.is_empty() || key.contains(['=', '\0']))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid environment variable",
        ));
    }
    let mut vars: Vec<_> = std::env::vars_os().collect();
    for (key, value) in set {
        vars.retain(|(existing, _)| !existing.to_string_lossy().eq_ignore_ascii_case(key));
        vars.push((key.into(), value.into()));
    }
    vars.retain(|(key, _)| {
        !remove
            .iter()
            .any(|removed| key.to_string_lossy().eq_ignore_ascii_case(removed))
    });
    vars.sort_by_cached_key(|(key, _)| key.to_string_lossy().to_uppercase());
    let mut block = Vec::new();
    for (key, value) in vars {
        block.extend(key.encode_wide());
        block.push('=' as u16);
        block.extend(value.encode_wide());
        block.push(0);
    }
    block.push(0);
    if block.len() == 1 {
        block.push(0);
    }
    Ok(block)
}
