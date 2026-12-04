//! Process supervision for the Python JSONL Sidecar.
//!
//! This crate intentionally owns only process and stream mechanics. Archive
//! state, retries, persistence, and the decision that a job is complete stay
//! in the Desktop application.

use std::io::{self, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, TryRecvError};
use std::thread;
use std::time::Duration;

use xarchive_protocol::{
    SIDECAR_PROTOCOL_VERSION, SidecarV2Command, SidecarV2EventType, write_json_line,
};

mod error;
mod events;
mod readers;

pub use error::{StartupFailureOwner, SupervisorError};
pub use events::SupervisorEvent;

/// The environment changes a child process needs before it starts.
///
/// Removals matter as much as additions: a process that inherits `HTTP_PROXY`
/// cannot be made direct by setting an empty value, and some tools treat an
/// empty proxy variable as a configured one.
#[derive(Clone, Debug, Default)]
pub struct ChildProcessEnvironment {
    pub set: Vec<(String, String)>,
    pub remove: Vec<String>,
}

impl ChildProcessEnvironment {
    pub fn new(set: Vec<(String, String)>, remove: Vec<String>) -> Self {
        Self { set, remove }
    }
}

impl From<&[(String, String)]> for ChildProcessEnvironment {
    fn from(set: &[(String, String)]) -> Self {
        Self {
            set: set.to_vec(),
            remove: Vec::new(),
        }
    }
}

fn with_utf8_environment(set: &[(String, String)]) -> Vec<(String, String)> {
    let mut merged = Vec::with_capacity(set.len() + 2);
    if !set
        .iter()
        .any(|(key, _)| key.eq_ignore_ascii_case("PYTHONUTF8"))
    {
        merged.push(("PYTHONUTF8".to_owned(), "1".to_owned()));
    }
    if !set
        .iter()
        .any(|(key, _)| key.eq_ignore_ascii_case("PYTHONIOENCODING"))
    {
        merged.push(("PYTHONIOENCODING".to_owned(), "utf-8".to_owned()));
    }
    merged.extend(set.iter().cloned());
    merged
}

pub struct SidecarSupervisor {
    child: Option<Child>,
    #[cfg(target_os = "linux")]
    containment: Option<xarchive_workflow::linux_containment::LinuxContainment>,
    #[cfg(windows)]
    windows_containment: Option<xarchive_workflow::windows_containment::WindowsWriterJob>,
    #[cfg(windows)]
    anonymous_job: Option<xarchive_workflow::windows_containment::AnonymousProcessJob>,
    stdin: Option<Box<dyn Write + Send>>,
    events: Receiver<SupervisorEvent>,
    readers: Vec<thread::JoinHandle<()>>,
}
impl SidecarSupervisor {
    /// CROSS_PLATFORM_CHANGE_REQUIRED: opt-in trusted-tool containment.
    /// The caller supplies an exclusively owned group; shutdown retains it
    /// until kill/drain and group removal succeed.
    #[cfg(target_os = "linux")]
    pub fn spawn_contained(
        owner: xarchive_workflow::linux_containment::LinuxContainment,
        python: &std::path::Path,
        launcher: &std::path::Path,
        program: &std::path::Path,
        args: &[&str],
    ) -> Result<Self, SupervisorError> {
        Self::spawn_contained_with_environment(
            owner,
            python,
            launcher,
            program,
            args,
            &ChildProcessEnvironment::default(),
        )
    }

    #[cfg(target_os = "linux")]
    pub fn spawn_contained_with_environment(
        mut owner: xarchive_workflow::linux_containment::LinuxContainment,
        python: &std::path::Path,
        launcher: &std::path::Path,
        program: &std::path::Path,
        args: &[&str],
        environment: &ChildProcessEnvironment,
    ) -> Result<Self, SupervisorError> {
        let mut remove = environment.remove.clone();
        if !remove.is_empty() {
            remove.extend(
                std::env::vars_os()
                    .map(|(key, _)| key.to_string_lossy().into_owned())
                    .filter(|key| xarchive_core::is_proxy_environment_key(key)),
            );
        }
        let set = with_utf8_environment(&environment.set);
        let pipes =
            owner.spawn_piped_with_environment(python, launcher, program, args, &set, &remove);
        let (stdin, stdout, stderr) = match pipes {
            Ok(pipes) => pipes,
            Err(error) => {
                let (_sender, events) = mpsc::channel();
                let mut supervisor = Self {
                    child: None,
                    containment: Some(owner),
                    stdin: None,
                    events,
                    readers: Vec::new(),
                };
                return Err(match supervisor.shutdown() {
                    Ok(()) => SupervisorError::Spawn(error),
                    Err(_) => SupervisorError::StartupCleanupIncomplete(StartupFailureOwner::new(
                        supervisor,
                        SupervisorError::Spawn(error),
                    )),
                });
            }
        };
        let (sender, events) = mpsc::channel();
        let readers = vec![
            readers::spawn_stdout_reader(stdout, sender.clone()),
            readers::spawn_stderr_reader(stderr, sender),
        ];
        Ok(Self {
            child: None,
            containment: Some(owner),
            stdin: Some(Box::new(stdin)),
            events,
            readers,
        })
    }
    /// Start the Sidecar inside its registered Windows writer job.
    #[cfg(windows)]
    pub fn spawn_windows_contained_with_environment(
        mut owner: xarchive_workflow::windows_containment::WindowsWriterJob,
        program: &std::path::Path,
        args: &[&str],
        environment: &ChildProcessEnvironment,
    ) -> Result<Self, SupervisorError> {
        let mut remove = environment.remove.clone();
        if !remove.is_empty() {
            remove.extend(
                std::env::vars_os()
                    .map(|(key, _)| key.to_string_lossy().into_owned())
                    .filter(|key| xarchive_core::is_proxy_environment_key(key)),
            );
        }
        let set = with_utf8_environment(&environment.set);
        let pipes = owner
            .start_desktop_keeper()
            .and_then(|()| owner.spawn_piped_with_environment(program, args, &set, &remove));
        let (stdin, stdout, stderr) = match pipes {
            Ok(pipes) => pipes,
            Err(error) => {
                let (_sender, events) = mpsc::channel();
                let mut supervisor = Self {
                    child: None,
                    windows_containment: Some(owner),
                    anonymous_job: None,
                    stdin: None,
                    events,
                    readers: Vec::new(),
                };
                return Err(match supervisor.shutdown() {
                    Ok(()) => SupervisorError::Spawn(error),
                    Err(_) => SupervisorError::StartupCleanupIncomplete(StartupFailureOwner::new(
                        supervisor,
                        SupervisorError::Spawn(error),
                    )),
                });
            }
        };
        let (sender, events) = mpsc::channel();
        let readers = vec![
            readers::spawn_stdout_reader(stdout, sender.clone()),
            readers::spawn_stderr_reader(stderr, sender),
        ];
        Ok(Self {
            child: None,
            windows_containment: Some(owner),
            anonymous_job: None,
            stdin: Some(Box::new(stdin)),
            events,
            readers,
        })
    }

    pub fn spawn(program: &str, args: &[&str]) -> Result<Self, SupervisorError> {
        Self::spawn_with_env(program, args, &[])
    }

    pub fn spawn_with_env(
        program: &str,
        args: &[&str],
        env: &[(String, String)],
    ) -> Result<Self, SupervisorError> {
        Self::spawn_with_environment(program, args, &env.into())
    }

    /// Spawn with explicit additions and removals.
    ///
    /// Removals are applied after additions, so a key listed in both is removed.
    /// That ordering keeps a "must not be proxied" guarantee from being undone
    /// by an inherited or duplicated setting.
    pub fn spawn_with_environment(
        program: &str,
        args: &[&str],
        environment: &ChildProcessEnvironment,
    ) -> Result<Self, SupervisorError> {
        let mut command = Command::new(program);
        hide_console_window(&mut command);
        let set = with_utf8_environment(&environment.set);
        command.args(args).envs(
            set.iter()
                .map(|(key, value)| (key.as_str(), value.as_str())),
        );
        for key in &environment.remove {
            command.env_remove(key);
        }
        // Windows environment names are case-insensitive, so a mixed spelling
        // inherited from the launching shell would survive the exact-match
        // removals above and re-enable the proxy in the child. This runs only
        // when a removal was requested; `System` must keep what it inherited.
        if !environment.remove.is_empty() {
            for key in std::env::vars_os().map(|(key, _)| key) {
                let name = key.to_string_lossy().into_owned();
                if xarchive_core::is_proxy_environment_key(&name) {
                    command.env_remove(&name);
                }
            }
        }
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        configure_process_group(&mut command);
        let mut child = command.spawn().map_err(SupervisorError::Spawn)?;
        #[cfg(windows)]
        let anonymous_job = {
            let job =
                xarchive_workflow::windows_containment::AnonymousProcessJob::create_kill_on_close()
                    .map_err(SupervisorError::Spawn)?;
            if let Err(error) = job.assign_pid(child.id()) {
                let _ = child.kill();
                let _ = child.wait();
                return Err(SupervisorError::Spawn(error));
            }
            Some(job)
        };
        let stdin = child.stdin.take().ok_or_else(|| {
            SupervisorError::Spawn(io::Error::other("sidecar stdin was not piped"))
        })?;
        let stdout = child.stdout.take().ok_or_else(|| {
            SupervisorError::Spawn(io::Error::other("sidecar stdout was not piped"))
        })?;
        let stderr = child.stderr.take().ok_or_else(|| {
            SupervisorError::Spawn(io::Error::other("sidecar stderr was not piped"))
        })?;

        let (sender, events) = mpsc::channel();
        let readers = vec![
            readers::spawn_stdout_reader(stdout, sender.clone()),
            readers::spawn_stderr_reader(stderr, sender),
        ];

        Ok(Self {
            child: Some(child),
            #[cfg(target_os = "linux")]
            containment: None,
            #[cfg(windows)]
            windows_containment: None,
            #[cfg(windows)]
            anonymous_job,
            stdin: Some(Box::new(stdin)),
            events,
            readers,
        })
    }

    pub fn send_v2(&mut self, command: &SidecarV2Command) -> Result<(), SupervisorError> {
        let stdin = self.stdin.as_mut().ok_or(SupervisorError::NotRunning)?;
        write_json_line(stdin, command).map_err(SupervisorError::Send)
    }

    pub fn send_v2_cancel(
        &mut self,
        request_id: impl Into<String>,
        job_id: impl Into<String>,
    ) -> Result<(), SupervisorError> {
        self.send_v2(&SidecarV2Command {
            protocol_version: SIDECAR_PROTOCOL_VERSION,
            request_id: request_id.into(),
            cmd: xarchive_protocol::SidecarV2CommandType::Cancel,
            job_id: job_id.into(),
            url: None,
            browser: None,
            profile: None,
            staging_dir: None,
            cookies_file: None,
            user_args: Vec::new(),
        })
    }

    pub fn send_v2_shutdown(
        &mut self,
        request_id: impl Into<String>,
    ) -> Result<(), SupervisorError> {
        self.send_v2(&SidecarV2Command {
            protocol_version: SIDECAR_PROTOCOL_VERSION,
            request_id: request_id.into(),
            cmd: xarchive_protocol::SidecarV2CommandType::Shutdown,
            job_id: "system".to_owned(),
            url: None,
            browser: None,
            profile: None,
            staging_dir: None,
            cookies_file: None,
            user_args: Vec::new(),
        })
    }

    /// Request account discovery for one profile URL.
    ///
    /// The batch id travels as the v2 `job_id` so every candidate event of this
    /// discovery run is fenced to one batch without a separate correlation
    /// channel.
    pub fn send_v2_discover(
        &mut self,
        request_id: impl Into<String>,
        batch_id: impl Into<String>,
        profile_url: impl Into<String>,
        browser: Option<String>,
        profile: Option<String>,
    ) -> Result<(), SupervisorError> {
        self.send_v2(&SidecarV2Command::discover(
            request_id,
            batch_id,
            profile_url,
            browser,
            profile,
        ))
    }

    /// Request a gallery-dl download with task-scoped user argv entries.
    /// Policy validation belongs to the Rust task/settings boundary; this
    /// method only carries the already-validated snapshot across the protocol.
    #[allow(clippy::too_many_arguments)] // Mirrors SidecarV2Command::download's own fields one-for-one.
    pub fn send_v2_download(
        &mut self,
        request_id: impl Into<String>,
        job_id: impl Into<String>,
        url: impl Into<String>,
        browser: Option<String>,
        profile: Option<String>,
        staging_dir: impl Into<String>,
        user_args: Vec<String>,
    ) -> Result<(), SupervisorError> {
        self.send_v2(&SidecarV2Command::download(
            request_id,
            job_id,
            url,
            browser,
            profile,
            staging_dir,
            user_args,
        ))
    }

    /// Spawn a sidecar and require the capability-bearing `hello -> ready`
    /// handshake.
    ///
    /// The stdout reader only accepts protocol v2 events, so a worker that
    /// answers with a legacy protocol line fails the handshake instead of being
    /// accepted as a fallback.
    pub fn spawn_ready_v2(
        program: &str,
        args: &[&str],
        timeout: Duration,
    ) -> Result<Self, SupervisorError> {
        Self::spawn_ready_v2_with_env(program, args, &[], timeout)
    }

    pub fn spawn_ready_v2_with_env(
        program: &str,
        args: &[&str],
        env: &[(String, String)],
        timeout: Duration,
    ) -> Result<Self, SupervisorError> {
        Self::spawn_ready_v2_with_environment(program, args, &env.into(), timeout)
    }

    /// Spawn with explicit environment additions and removals, then require the
    /// capability-bearing handshake.
    pub fn spawn_ready_v2_with_environment(
        program: &str,
        args: &[&str],
        environment: &ChildProcessEnvironment,
        timeout: Duration,
    ) -> Result<Self, SupervisorError> {
        let supervisor = Self::spawn_with_environment(program, args, environment)?;
        supervisor.require_ready_v2(timeout)
    }

    /// Reuses the identical handshake and explicit cleanup for contained workers.
    pub fn require_ready_v2(mut self, timeout: Duration) -> Result<Self, SupervisorError> {
        let result = self.handshake_v2(timeout);
        match result {
            Ok(()) => Ok(self),
            Err(error) => match self.shutdown() {
                Ok(()) => Err(error),
                Err(_) => Err(SupervisorError::StartupCleanupIncomplete(
                    StartupFailureOwner::new(self, error),
                )),
            },
        }
    }

    fn handshake_v2(&mut self, timeout: Duration) -> Result<(), SupervisorError> {
        let supervisor = self;
        supervisor.send_v2(&xarchive_protocol::SidecarV2Command::hello(
            "desktop-hello-v2",
        ))?;
        let deadline = std::time::Instant::now() + timeout;
        loop {
            let remaining = deadline.saturating_duration_since(std::time::Instant::now());
            if remaining.is_zero() {
                return match supervisor.shutdown() {
                    Ok(()) => Err(SupervisorError::HandshakeTimeout),
                    Err(error) => Err(error),
                };
            }
            match supervisor.recv_timeout(remaining)? {
                Some(SupervisorEvent::V2(event)) if event.event == SidecarV2EventType::Ready => {
                    event
                        .validate()
                        .map_err(|error| SupervisorError::HandshakeFailed(error.to_string()))?;
                    if event.protocol_version != SIDECAR_PROTOCOL_VERSION
                        || event.job_id != "system"
                        || event.request_id.as_deref() != Some("desktop-hello-v2")
                        || !xarchive_protocol::has_required_capabilities(
                            event.capabilities.as_deref().unwrap_or(&[]),
                        )
                    {
                        return match supervisor.shutdown() {
                            Ok(()) => Err(SupervisorError::HandshakeFailed(
                                "invalid v2 ready identity or capabilities".to_owned(),
                            )),
                            Err(error) => Err(error),
                        };
                    }
                    return Ok(());
                }
                Some(SupervisorEvent::Exited(result)) => {
                    return Err(SupervisorError::HandshakeFailed(format!(
                        "sidecar exited during v2 handshake: {result:?}"
                    )));
                }
                Some(SupervisorEvent::ProtocolError { message, .. }) => {
                    return match supervisor.shutdown() {
                        Ok(()) => Err(SupervisorError::HandshakeFailed(message)),
                        Err(error) => Err(error),
                    };
                }
                Some(_) | None => {}
            }
        }
    }

    pub fn try_recv(&self) -> Result<Option<SupervisorEvent>, SupervisorError> {
        match self.events.try_recv() {
            Ok(event) => Ok(Some(event)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(SupervisorError::NotRunning),
        }
    }

    /// Wait for one event without blocking indefinitely.
    pub fn recv_timeout(
        &self,
        timeout: Duration,
    ) -> Result<Option<SupervisorEvent>, SupervisorError> {
        match self.events.recv_timeout(timeout) {
            Ok(event) => Ok(Some(event)),
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => Err(SupervisorError::NotRunning),
        }
    }

    pub fn is_running(&mut self) -> Result<bool, SupervisorError> {
        Ok(self.poll_exit()?.is_none())
    }

    /// Check whether the child has exited without blocking the Desktop event loop.
    pub fn poll_exit(&mut self) -> Result<Option<std::process::ExitStatus>, SupervisorError> {
        #[cfg(target_os = "linux")]
        if let Some(owner) = self.containment.as_mut() {
            return owner.poll_exit().map_err(SupervisorError::Spawn);
        }
        #[cfg(windows)]
        if let Some(owner) = self.windows_containment.as_ref() {
            return owner.poll_writer_exit().map_err(SupervisorError::Spawn);
        }
        let child = self.child.as_mut().ok_or(SupervisorError::NotRunning)?;
        child.try_wait().map_err(SupervisorError::Spawn)
    }

    pub fn close_stdin(&mut self) {
        self.stdin.take();
    }

    /// Stop the process and join owned output readers within the shutdown bound.
    ///
    /// This reports local process/reader cleanup only; it does not prove that
    /// descendants escaped from the process group have exited.
    pub fn shutdown(&mut self) -> Result<(), SupervisorError> {
        if self.child.is_some() && self.stdin.is_some() {
            let _ = self.send_v2_shutdown("supervisor-shutdown");
        }
        self.close_stdin();
        let mut failures = Vec::new();
        #[cfg(target_os = "linux")]
        if let Some(owner) = self.containment.as_mut() {
            match owner
                .stop_and_drain(Duration::from_secs(5))
                .and_then(|()| owner.remove_group())
            {
                Ok(()) => self.containment = None,
                Err(error) => failures.push(format!("containment cleanup: {error}")),
            }
        }
        #[cfg(windows)]
        if let Some(owner) = self.windows_containment.as_mut() {
            match owner.stop_and_drain(Duration::from_secs(5)) {
                Ok(()) => self.windows_containment = None,
                Err(error) => failures.push(format!("containment cleanup: {error}")),
            }
        }
        if let Some(mut child) = self.child.take() {
            // Allow the Python worker a brief grace window to run its own
            // `terminate_tree` cleanup on detached descendants before forcing.
            let grace_deadline = std::time::Instant::now() + Duration::from_millis(600);
            let mut exited = false;
            loop {
                match child.try_wait() {
                    Ok(Some(_)) => {
                        exited = true;
                        break;
                    }
                    Ok(None) => {
                        if std::time::Instant::now() >= grace_deadline {
                            break;
                        }
                        thread::sleep(Duration::from_millis(15));
                    }
                    Err(error) => {
                        failures.push(format!("poll Sidecar process: {error}"));
                        break;
                    }
                }
            }
            if !exited {
                #[cfg(windows)]
                if let Some(job) = self.anonymous_job.as_ref() {
                    let _ = job.terminate();
                }
            }
            // Always signal the process group / tree even when the direct
            // child has already exited, so orphaned descendants in the group
            // are still reclaimed.
            terminate_process_tree(&mut child);
            if !exited && let Err(error) = child.wait() {
                failures.push(format!("wait for Sidecar process: {error}"));
            }
        }
        #[cfg(windows)]
        {
            self.anonymous_job = None;
        }
        // Readers remain owned even when a descendant retains a pipe. Never
        // block shutdown indefinitely on a writer outside the process group.
        let deadline = std::time::Instant::now() + Duration::from_secs(1);
        while self.readers.iter().any(|reader| !reader.is_finished())
            && std::time::Instant::now() < deadline
        {
            thread::sleep(Duration::from_millis(10));
        }
        let mut pending = Vec::new();
        for reader in self.readers.drain(..) {
            if reader.is_finished() {
                if reader.join().is_err() {
                    failures.push("Sidecar output reader panicked".to_owned());
                }
            } else {
                pending.push(reader);
            }
        }
        self.readers = pending;
        if !self.readers.is_empty() {
            failures.push("output readers are still running".to_owned());
        }
        if failures.is_empty() {
            Ok(())
        } else {
            Err(SupervisorError::ShutdownIncomplete(failures.join("; ")))
        }
    }

    /// A stopped direct child alone is insufficient: pipe readers may still
    /// be held open by descendant writers. This is not process-tree proof.
    pub fn readers_finished(&self) -> bool {
        self.readers.iter().all(|reader| reader.is_finished())
    }

    /// Wait briefly for a protocol shutdown before using the forceful fallback.
    /// `true` requires both direct-child exit and completed pipe readers, but
    /// does not authorize publication or prove escaped descendants have exited.
    pub fn wait_for_exit(&mut self, timeout: Duration) -> Result<bool, SupervisorError> {
        let has_process = self.child.is_some();
        #[cfg(target_os = "linux")]
        let has_process = has_process || self.containment.is_some();
        #[cfg(windows)]
        let has_process = has_process || self.windows_containment.is_some();
        if !has_process {
            return self.shutdown().map(|()| true);
        }
        let deadline = std::time::Instant::now() + timeout;
        loop {
            if self.poll_exit()?.is_some() {
                // Preserve the process-group identity until descendants have
                // been signalled, even when the group leader has already exited.
                return self.shutdown().map(|()| true);
            }
            if std::time::Instant::now() >= deadline {
                return Ok(false);
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
}

fn hide_console_window(command: &mut Command) {
    #[cfg(not(target_os = "windows"))]
    let _ = command;
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
}

fn configure_process_group(command: &mut Command) {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // The Sidecar and every child it starts must be isolated from the
        // Desktop process group so cancellation cannot leave gallery-dl or a
        // helper process writing into a released staging directory.
        command.process_group(0);
    }
    #[cfg(not(unix))]
    let _ = command;
}

fn terminate_process_tree(child: &mut Child) {
    #[cfg(unix)]
    {
        use nix::sys::signal::{Signal, kill};
        use nix::unistd::Pid;

        let process_group = Pid::from_raw(-(child.id() as i32));
        // Best effort: the direct child is still killed below if the group is
        // already gone or the platform refuses the signal.
        let _ = kill(process_group, Signal::SIGTERM);
        thread::sleep(Duration::from_millis(25));
        let _ = kill(process_group, Signal::SIGKILL);
    }
    #[cfg(windows)]
    {
        let mut taskkill = Command::new("taskkill");
        hide_console_window(&mut taskkill);
        let _ = taskkill
            .args(["/PID", &child.id().to_string(), "/T", "/F"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    let _ = child.kill();
}

impl Drop for SidecarSupervisor {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::time::Duration;

    #[cfg(unix)]
    #[test]
    fn shutdown_joins_owned_pipe_readers_and_is_idempotent() {
        let mut supervisor =
            SidecarSupervisor::spawn("/bin/sh", &["-c", "cat >/dev/null"]).expect("shell fixture");
        assert_eq!(supervisor.readers.len(), 2);
        supervisor.shutdown().expect("shutdown joins readers");
        assert!(supervisor.child.is_none());
        assert!(supervisor.readers.is_empty(), "both readers joined");
        assert!(supervisor.readers_finished());
        supervisor.shutdown().expect("repeat shutdown");
    }

    #[cfg(unix)]
    #[test]
    fn exit_wait_does_not_report_success_with_an_unfinished_reader() {
        let mut supervisor =
            SidecarSupervisor::spawn("/bin/sh", &["-c", "exit 0"]).expect("shell fixture");
        let (release, blocked) = mpsc::channel();
        supervisor.readers.push(thread::spawn(move || {
            let _ = blocked.recv();
        }));
        assert!(matches!(
            supervisor.wait_for_exit(Duration::from_secs(2)),
            Err(SupervisorError::ShutdownIncomplete(message))
                if message.contains("output readers are still running")
        ));
        assert!(supervisor.child.is_none());
        assert!(!supervisor.readers_finished());
        release.send(()).expect("release reader");
        assert!(
            supervisor
                .wait_for_exit(Duration::from_secs(2))
                .expect("retry wait")
        );
        assert!(supervisor.readers.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn shutdown_reports_reader_join_panic() {
        let mut supervisor =
            SidecarSupervisor::spawn("/bin/sh", &["-c", "exit 0"]).expect("shell fixture");
        let _ = supervisor
            .child
            .as_mut()
            .expect("child")
            .wait()
            .expect("wait");
        supervisor
            .readers
            .push(thread::spawn(|| panic!("reader fixture panic")));
        assert!(matches!(
            supervisor.shutdown(),
            Err(SupervisorError::ShutdownIncomplete(message))
                if message.contains("reader panicked")
        ));
        assert!(supervisor.readers.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn exit_wait_timeout_preserves_the_running_child() {
        let mut supervisor =
            SidecarSupervisor::spawn("/bin/sh", &["-c", "cat >/dev/null"]).expect("shell fixture");
        assert!(!supervisor.wait_for_exit(Duration::ZERO).expect("timeout"));
        assert!(supervisor.child.is_some());
        supervisor.shutdown().expect("shutdown after timeout");
        assert!(supervisor.wait_for_exit(Duration::ZERO).expect("stopped"));
    }

    #[cfg(unix)]
    #[test]
    fn parent_exit_still_closes_descendant_owned_pipes() {
        let mut supervisor = SidecarSupervisor::spawn("/bin/sh", &["-c", "sleep 30 & exit 0"])
            .expect("parent and descendant fixture");
        assert!(
            supervisor
                .wait_for_exit(Duration::from_secs(2))
                .expect("parent exits")
        );
        assert!(supervisor.child.is_none());
        assert!(
            supervisor.readers.is_empty(),
            "descendant pipes closed and readers joined"
        );
    }

    #[cfg(unix)]
    #[test]
    fn startup_failure_owner_retries_cleanup_on_the_same_supervisor() {
        let mut supervisor =
            SidecarSupervisor::spawn("/bin/sh", &["-c", "exit 0"]).expect("spawn cleanup fixture");
        let _ = supervisor
            .child
            .as_mut()
            .expect("child retained")
            .wait()
            .expect("child exits");
        let (release, blocked) = mpsc::channel();
        supervisor.readers.push(thread::spawn(move || {
            let _ = blocked.recv();
        }));

        let failure = SupervisorError::StartupCleanupIncomplete(StartupFailureOwner::new(
            supervisor,
            SupervisorError::HandshakeFailed("fixture ready failure".into()),
        ));
        let owner = match failure {
            SupervisorError::StartupCleanupIncomplete(owner) => owner,
            other => panic!("unexpected startup result: {other:?}"),
        };
        let owner = owner
            .retry_cleanup()
            .expect_err("blocked reader must retain failed-start owner");
        release.send(()).expect("release the same owned reader");
        assert!(matches!(
            owner.retry_cleanup(),
            Ok(SupervisorError::HandshakeFailed(message)) if message == "fixture ready failure"
        ));
    }

    #[test]
    fn with_utf8_environment_injects_defaults_and_respects_overrides() {
        let base = with_utf8_environment(&[]);
        assert!(base.contains(&("PYTHONUTF8".to_owned(), "1".to_owned())));
        assert!(base.contains(&("PYTHONIOENCODING".to_owned(), "utf-8".to_owned())));

        let custom = with_utf8_environment(&[("PYTHONUTF8".to_owned(), "0".to_owned())]);
        assert_eq!(custom.iter().filter(|(k, _)| k == "PYTHONUTF8").count(), 1);
        assert!(custom.contains(&("PYTHONUTF8".to_owned(), "0".to_owned())));
        assert!(custom.contains(&("PYTHONIOENCODING".to_owned(), "utf-8".to_owned())));
    }

    #[test]
    fn parses_v2_event_from_json() {
        let (sender, receiver) = mpsc::channel();
        readers::spawn_stdout_reader(
            "{\"protocol_version\":2,\"event\":\"extraction_started\",\"job_id\":\"job-1\",\"request_id\":\"request-1\"}\n".as_bytes(),
            sender,
        );

        match receiver.recv().expect("v2 event") {
            SupervisorEvent::V2(event) => {
                assert_eq!(event.protocol_version, 2);
                assert_eq!(
                    event.event,
                    xarchive_protocol::SidecarV2EventType::ExtractionStarted
                );
                assert_eq!(event.job_id, "job-1");
            }
            other => panic!("unexpected event: {other:?}"),
        }
    }

    #[test]
    fn rejects_legacy_protocol_line_as_protocol_error() {
        let (sender, receiver) = mpsc::channel();
        readers::spawn_stdout_reader(
            "{\"protocol_version\":1,\"event\":\"ready\",\"job_id\":\"system\"}\n".as_bytes(),
            sender,
        );

        match receiver.recv().expect("protocol error") {
            SupervisorEvent::ProtocolError { line, message } => {
                assert!(message.contains("unsupported sidecar protocol version"));
                assert!(line.contains("\"protocol_version\":1"));
            }
            other => panic!("unexpected event: {other:?}"),
        }
    }

    #[test]
    fn reports_invalid_json_without_stopping_reader() {
        let (sender, receiver) = mpsc::channel();
        let input = concat!(
            "not-json\n",
            "{\"protocol_version\":2,\"event\":\"extraction_started\",\"job_id\":\"job-1\",\"request_id\":\"request-1\"}\n"
        );
        readers::spawn_stdout_reader(input.as_bytes(), sender);

        assert!(matches!(
            receiver.recv().expect("protocol error"),
            SupervisorEvent::ProtocolError { .. }
        ));
        assert!(matches!(
            receiver.recv().expect("v2 event"),
            SupervisorEvent::V2(_)
        ));
    }

    #[test]
    fn reports_missing_protocol_version() {
        let (sender, receiver) = mpsc::channel();
        readers::spawn_stdout_reader("{\"event\":\"ready\"}\n".as_bytes(), sender);

        match receiver.recv().expect("protocol error") {
            SupervisorEvent::ProtocolError { message, .. } => {
                assert!(message.contains("missing protocol_version"));
            }
            other => panic!("unexpected event: {other:?}"),
        }
    }

    #[test]
    fn spawn_ready_v2_completes_the_capability_handshake() {
        let python = env::var("PYTHON").unwrap_or_else(|_| "python3".into());
        let script = r#"
import json, sys
for line in sys.stdin:
    command = json.loads(line)
    if command['cmd'] == 'hello':
        print(json.dumps({'protocol_version': 2, 'event': 'ready', 'job_id': 'system', 'request_id': command['request_id'], 'capabilities': ['extract_media', 'download_media', 'cancel_active_extraction', 'structured_media_plan', 'account_discovery']}), flush=True)
    elif command['cmd'] == 'shutdown':
        break
"#;
        let mut supervisor = match SidecarSupervisor::spawn_ready_v2(
            &python,
            &["-c", script],
            Duration::from_secs(5),
        ) {
            Ok(supervisor) => supervisor,
            Err(SupervisorError::Spawn(_)) => return,
            Err(error) => panic!("unexpected supervisor error: {error}"),
        };

        assert!(supervisor.is_running().expect("sidecar running"));
        supervisor
            .send_v2_shutdown("desktop-shutdown")
            .expect("send shutdown");
        supervisor.close_stdin();
        assert!(
            supervisor
                .wait_for_exit(Duration::from_secs(2))
                .expect("wait for exit")
        );
    }

    #[test]
    fn spawn_ready_v2_rejects_worker_without_required_capabilities() {
        let python = env::var("PYTHON").unwrap_or_else(|_| "python3".into());
        let script = r#"
import json, sys
for line in sys.stdin:
    command = json.loads(line)
    if command['cmd'] == 'hello':
        print(json.dumps({'protocol_version': 2, 'event': 'ready', 'job_id': 'system', 'request_id': command['request_id'], 'capabilities': ['extract_media']}), flush=True)
    elif command['cmd'] == 'shutdown':
        break
"#;
        match SidecarSupervisor::spawn_ready_v2(&python, &["-c", script], Duration::from_secs(5)) {
            Ok(mut supervisor) => {
                supervisor.shutdown().expect("shutdown rejected worker");
                panic!("worker without required capabilities must be rejected");
            }
            Err(SupervisorError::Spawn(_)) => {}
            Err(SupervisorError::HandshakeFailed(message)) => {
                assert!(
                    message.contains("capabilities"),
                    "unexpected message: {message}"
                );
            }
            Err(error) => panic!("unexpected supervisor error: {error}"),
        }
    }
}
