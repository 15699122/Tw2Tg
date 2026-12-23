use super::*;
use std::io::Write;
use std::time::{Duration, Instant};

fn find_desktop_keeper_exe() -> Option<PathBuf> {
    if let Some(raw) = std::env::var_os("TW2TG_DESKTOP_KEEPER_EXE")
        && !raw.is_empty()
    {
        return Some(PathBuf::from(raw));
    }

    let mut candidates = Vec::new();
    if let Some(target_dir) = std::env::var_os("CARGO_TARGET_DIR")
        && !target_dir.is_empty()
    {
        let target_dir = PathBuf::from(target_dir);
        candidates.push(target_dir.join("debug").join("xarchive-desktop.exe"));
        candidates.push(target_dir.join("release").join("xarchive-desktop.exe"));
    }
    if let Some(workspace_root) = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
    {
        candidates.push(
            workspace_root
                .join("target")
                .join("debug")
                .join("xarchive-desktop.exe"),
        );
        candidates.push(
            workspace_root
                .join("target")
                .join("release")
                .join("xarchive-desktop.exe"),
        );
    }
    if let Ok(current_exe) = std::env::current_exe()
        && let Some(profile_dir) = current_exe.parent().and_then(Path::parent)
    {
        candidates.push(profile_dir.join("xarchive-desktop.exe"));
    }

    candidates.into_iter().find(|path| path.is_file())
}

fn resolve_desktop_keeper_exe() -> PathBuf {
    find_desktop_keeper_exe().unwrap_or_else(|| {
        panic!(
            "xarchive-desktop.exe not found; run `cargo build -p xarchive-desktop --bin xarchive-desktop` \
             or set TW2TG_DESKTOP_KEEPER_EXE"
        )
    })
}

#[test]
fn closing_admission_waits_for_keeper_creation() {
    use std::sync::mpsc;
    let root = std::env::temp_dir().join(format!("tw2tg-keeper-admission-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let coordinator = crate::coordination::windows::WindowsCoordinator::new(&root).unwrap();
    let attempt = crate::AttemptIdentity::new("keeper-admission", 1).unwrap();
    let session = crate::ExecutionReservation::acquire(
        &coordinator,
        "keeper-admission",
        &root.join("archive"),
    )
    .unwrap()
    .bind_existing_attempt(attempt.clone())
    .unwrap();
    let publication = crate::writer_lifecycle::PublicationOwner::for_session(&session);
    let identity = WindowsWriterIdentity::new(&root, &attempt, "sidecar").unwrap();
    let mut job = WindowsWriterJob::create_recorded(&root, identity).unwrap();
    publication
        .registration()
        .register_windows(&mut job)
        .unwrap();
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let (attempted_tx, attempted_rx) = mpsc::channel();
    let (closed_tx, closed_rx) = mpsc::channel();
    std::thread::scope(|scope| {
        let job_ref = &mut job;
        let starter = scope.spawn(move || {
            job_ref.start_keeper_under_admission(|_| {
                entered_tx.send(()).unwrap();
                release_rx.recv().unwrap();
                Ok(())
            })
        });
        entered_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        let closer = scope.spawn(|| {
            attempted_tx.send(()).unwrap();
            let result = publication.close_admission();
            closed_tx.send(()).unwrap();
            result
        });
        attempted_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        let closed_while_starting = closed_rx.recv_timeout(Duration::from_millis(250));
        release_tx.send(()).unwrap();
        starter.join().unwrap().unwrap();
        closer.join().unwrap().unwrap();
        assert!(matches!(
            closed_while_starting,
            Err(mpsc::RecvTimeoutError::Timeout)
        ));
    });
    assert!(
        job.start_keeper_under_admission(|_| panic!("closed admission started keeper"))
            .is_err()
    );
    drop((job, publication));
    drop(session);
    drop(coordinator);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn registered_piped_writer_refuses_publication_without_descendant_proof() {
    use std::io::BufRead;
    let root = std::env::temp_dir().join(format!("tw2tg-piped-writer-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let coordinator = crate::coordination::windows::WindowsCoordinator::new(&root).unwrap();
    let attempt = crate::AttemptIdentity::new("piped-job", 1).unwrap();
    let session =
        crate::ExecutionReservation::acquire(&coordinator, "piped-job", &root.join("archive"))
            .unwrap()
            .bind_existing_attempt(attempt.clone())
            .unwrap();
    let publication = crate::writer_lifecycle::PublicationOwner::for_session(&session);
    let registration = publication.registration();
    let identity = WindowsWriterIdentity::new(&root, &attempt, "sidecar").unwrap();
    let mut job = WindowsWriterJob::create_recorded(&root, identity).unwrap();
    registration.register_windows(&mut job).unwrap();
    let desktop = resolve_desktop_keeper_exe();
    job.keeper = Some(
        job.start_keeper(&desktop, &["--xarchive-writer-keeper"])
            .unwrap(),
    );
    let executable = PathBuf::from(std::env::var_os("SystemRoot").unwrap())
        .join("System32")
        .join("WindowsPowerShell")
        .join("v1.0")
        .join("powershell.exe");
    let script = "[Console]::Out.WriteLine($env:TW2TG_PIPE_TEST); [Console]::Out.WriteLine([Console]::In.ReadLine()); Start-Sleep -Seconds 20";
    let (mut stdin, stdout, stderr) = job
        .spawn_piped_with_environment(
            &executable,
            &["-NoProfile", "-NonInteractive", "-Command", script],
            &[("TW2TG_PIPE_TEST".into(), "bound".into())],
            &[],
        )
        .unwrap();
    stdin.write_all(b"hello\n").unwrap();
    let mut stdout = std::io::BufReader::new(stdout);
    let mut first = String::new();
    let mut second = String::new();
    stdout.read_line(&mut first).unwrap();
    stdout.read_line(&mut second).unwrap();
    assert_eq!(first.trim(), "bound");
    assert_eq!(second.trim(), "hello");
    assert!(job.poll_writer_exit().unwrap().is_none());
    publication.close_admission().unwrap();
    assert_eq!(
        publication.authorize(&session).err(),
        Some(crate::writer_lifecycle::PublicationError::IncompleteDrain)
    );
    drop(stdin);
    job.stop_and_drain(Duration::from_secs(10)).unwrap();
    assert!(job.poll_writer_exit().unwrap().is_some());
    let mut eof = String::new();
    assert_eq!(stdout.read_line(&mut eof).unwrap(), 0);
    let permit = publication
        .authorize(&session)
        .expect("IOCP drain certifies descendant exit and unlocks publication");
    assert_eq!(permit.attempt(), &attempt);
    drop((stdout, stderr, job, publication));
    drop(session);
    drop(coordinator);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn writer_identity_is_stable_across_workspace_case_aliases() {
    let base = std::env::var_os("TW2TG_WRITER_ID_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let root = base.join(format!("tw2tg-Identity-Alias-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let alias = PathBuf::from(root.to_str().unwrap().to_uppercase());
    assert_ne!(root, alias);
    let attempt = crate::AttemptIdentity::new("identity-alias", 1).unwrap();
    let original = WindowsWriterIdentity::new(&root, &attempt, "sidecar").unwrap();
    let alternate = WindowsWriterIdentity::new(&alias, &attempt, "sidecar").unwrap();
    let resolved =
        WindowsWriterIdentity::new(&root.canonicalize().unwrap(), &attempt, "sidecar").unwrap();
    assert_eq!(original, alternate);
    assert_eq!(original, resolved);
    assert_eq!(original.object_name(), alternate.object_name());
    let owner = WindowsWriterJob::create_recorded(&root, original).unwrap();
    let recovered = WindowsWriterJob::open_recorded(&root, alternate).unwrap();
    drop((owner, recovered));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn recorded_registration_rejects_mismatch_and_unstarted_drain() {
    let root = std::env::temp_dir().join(format!("tw2tg-job-registration-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let coordinator = crate::coordination::windows::WindowsCoordinator::new(&root).unwrap();
    let attempt = crate::AttemptIdentity::new("registered-job", 1).unwrap();
    let session =
        crate::ExecutionReservation::acquire(&coordinator, "registered-job", &root.join("archive"))
            .unwrap()
            .bind_existing_attempt(attempt.clone())
            .unwrap();
    let publication = crate::writer_lifecycle::PublicationOwner::for_session(&session);
    let registration = publication.registration();
    let foreign = WindowsWriterIdentity::new(
        &root,
        &crate::AttemptIdentity::new("foreign", 1).unwrap(),
        "sidecar",
    )
    .unwrap();
    let mut foreign_job = WindowsWriterJob::create_recorded(&root, foreign).unwrap();
    assert!(registration.register_windows(&mut foreign_job).is_err());
    let identity = WindowsWriterIdentity::new(&root, &attempt, "sidecar").unwrap();
    let mut job = WindowsWriterJob::create_recorded(&root, identity).unwrap();
    registration.register_windows(&mut job).unwrap();
    assert!(registration.register_windows(&mut job).is_err());
    publication.close_admission().unwrap();
    assert!(job.start_desktop_keeper().is_err());
    assert_eq!(
        publication.authorize(&session).err(),
        Some(crate::writer_lifecycle::PublicationError::IncompleteDrain)
    );
    job.stop_and_drain(Duration::from_secs(5)).unwrap();
    assert!(
        publication.authorize(&session).is_ok(),
        "unstarted job verified zero-process drain should authorize"
    );
    drop((job, foreign_job, publication));
    drop(session);
    drop(coordinator);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn records_are_exclusive_bound_and_absence_never_proves_drain() {
    let root = std::env::temp_dir().join(format!("tw2tg-job-record-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let attempt = crate::AttemptIdentity::new("recorded-job", 1).unwrap();
    let identity = WindowsWriterIdentity::new(&root, &attempt, "sidecar").unwrap();
    let owner = WindowsWriterJob::create_recorded(&root, identity.clone()).unwrap();
    assert!(WindowsWriterJob::create_recorded(&root, identity.clone()).is_err());
    let mut recovery = WindowsWriterJob::open_recorded(&root, identity.clone()).unwrap();
    recovery.stop_and_drain(Duration::from_secs(5)).unwrap();
    drop(recovery);
    drop(owner);
    assert!(WindowsWriterJob::open_recorded(&root, identity.clone()).is_err());
    std::fs::write(identity.record_path(&root), b"partial").unwrap();
    assert!(WindowsWriterJob::open_recorded(&root, identity).is_err());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn crash_owner_probe() {
    let Some(root) = std::env::var_os("TW2TG_KEEPER_PROBE_ROOT") else {
        return;
    };
    let root = PathBuf::from(root);
    let attempt = crate::AttemptIdentity::new("crash-owner-probe", 1).unwrap();
    let identity = WindowsWriterIdentity::new(&root, &attempt, "sidecar").unwrap();
    let mut job = WindowsWriterJob::create_recorded(&root, identity).unwrap();
    let executable = PathBuf::from(std::env::var_os("SystemRoot").unwrap())
        .join("System32")
        .join("WindowsPowerShell")
        .join("v1.0")
        .join("powershell.exe");
    let keeper = if let Some(desktop) = find_desktop_keeper_exe() {
        job.start_keeper(&desktop, &["--xarchive-writer-keeper"])
    } else {
        job.start_keeper(
            &executable,
            &[
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Start-Sleep -Seconds 20",
            ],
        )
    }
    .unwrap();
    assert_eq!(
        firehazard::process::get_exit_code_process(&keeper.process).unwrap(),
        259
    );
    let writer = job
        .spawn_test_writer(
            &executable,
            &[
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Start-Sleep -Seconds 20",
            ],
        )
        .unwrap();
    assert_eq!(
        firehazard::process::get_exit_code_process(&writer.process).unwrap(),
        259
    );
    std::fs::write(root.join("ready"), b"ready").unwrap();
    loop {
        std::thread::park();
    }
}

#[test]
fn successor_opens_and_drains_job_after_owner_is_killed() {
    let root = std::env::temp_dir().join(format!("tw2tg-job-crash-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let mut owner = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "windows_containment::tests::crash_owner_probe"])
        .env("TW2TG_KEEPER_PROBE_ROOT", &root)
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while !root.join("ready").exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    let ready = root.join("ready").exists();
    owner.kill().unwrap();
    owner.wait().unwrap();
    assert!(ready, "owner never established keeper");
    let attempt = crate::AttemptIdentity::new("crash-owner-probe", 1).unwrap();
    let identity = WindowsWriterIdentity::new(&root, &attempt, "sidecar").unwrap();
    let mut successor =
        WindowsWriterJob::open_recorded(&root, identity).expect("keeper lost after owner crash");
    let before: job::object::BasicAccountingInformation =
        job::query_information_job_object(&successor.job).unwrap();
    assert!(before.active_processes >= 2);
    successor.stop_and_drain(Duration::from_secs(10)).unwrap();
    let after: job::object::BasicAccountingInformation =
        job::query_information_job_object(&successor.job).unwrap();
    assert_eq!(after.active_processes, 0);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn keeper_retains_job_after_owner_drops_and_successor_drains() {
    let workspace = std::env::current_dir().unwrap();
    let attempt =
        crate::AttemptIdentity::new(format!("keeper-probe-{}", std::process::id()), 1).unwrap();
    let identity = WindowsWriterIdentity::new(&workspace, &attempt, "sidecar").unwrap();
    let mut owner = WindowsWriterJob::create(identity.clone()).unwrap();
    assert!(WindowsWriterJob::create(identity.clone()).is_err());
    let executable = PathBuf::from(std::env::var_os("SystemRoot").unwrap())
        .join("System32")
        .join("WindowsPowerShell")
        .join("v1.0")
        .join("powershell.exe");
    let keeper = owner
        .start_keeper(
            &executable,
            &[
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Start-Sleep -Seconds 20",
            ],
        )
        .unwrap();
    assert_eq!(
        firehazard::process::get_exit_code_process(&keeper.process).unwrap(),
        259
    );
    drop(owner);
    let mut successor = WindowsWriterJob::open(identity)
        .unwrap()
        .expect("keeper must retain job");
    assert!(
        successor
            .start_keeper(&executable, &["-Command", "exit"])
            .is_err()
    );
    let before: job::object::BasicAccountingInformation =
        job::query_information_job_object(&successor.job).unwrap();
    assert!(before.active_processes >= 1);
    successor.stop_and_drain(Duration::from_secs(10)).unwrap();
    let after: job::object::BasicAccountingInformation =
        job::query_information_job_object(&successor.job).unwrap();
    assert_eq!(after.active_processes, 0);
    assert_ne!(
        firehazard::process::get_exit_code_process(&keeper.process).unwrap(),
        259
    );
}

fn start_test_keeper(job: &mut WindowsWriterJob, executable: &Path) -> io::Result<()> {
    let keeper = if let Some(desktop) = find_desktop_keeper_exe() {
        job.start_keeper(&desktop, &["--xarchive-writer-keeper"])?
    } else {
        job.start_keeper(
            executable,
            &[
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Start-Sleep -Seconds 30",
            ],
        )?
    };
    job.keeper = Some(keeper);
    Ok(())
}

#[test]
fn orphaned_grandchild_blocks_publication_until_iocp_drain_completes() {
    use std::io::BufRead;
    let root = std::env::temp_dir().join(format!("tw2tg-grandchild-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir(&root).unwrap();
    let coordinator = crate::coordination::windows::WindowsCoordinator::new(&root).unwrap();
    let attempt = crate::AttemptIdentity::new("grandchild-job", 1).unwrap();
    let session =
        crate::ExecutionReservation::acquire(&coordinator, "grandchild-job", &root.join("archive"))
            .unwrap()
            .bind_existing_attempt(attempt.clone())
            .unwrap();
    let publication = crate::writer_lifecycle::PublicationOwner::for_session(&session);
    let identity = WindowsWriterIdentity::new(&root, &attempt, "sidecar").unwrap();
    let mut job = WindowsWriterJob::create_recorded(&root, identity).unwrap();
    publication
        .registration()
        .register_windows(&mut job)
        .unwrap();
    let executable = PathBuf::from(std::env::var_os("SystemRoot").unwrap())
        .join("System32")
        .join("WindowsPowerShell")
        .join("v1.0")
        .join("powershell.exe");
    start_test_keeper(&mut job, &executable).unwrap();
    let script = concat!(
        "$p = Start-Process -FilePath $PSHOME\\powershell.exe ",
        "-ArgumentList '-NoProfile','-NonInteractive','-Command','Start-Sleep -Seconds 30' ",
        "-PassThru -WindowStyle Hidden; ",
        "[Console]::Out.WriteLine($p.Id); [Console]::Out.Flush()"
    );
    let (_stdin, stdout, _stderr) = job
        .spawn_piped_with_environment(
            &executable,
            &["-NoProfile", "-NonInteractive", "-Command", script],
            &[],
            &[],
        )
        .unwrap();
    let mut reader = std::io::BufReader::new(stdout);
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    let grandchild_pid: usize = line.trim().parse().expect("grandchild PID");

    let deadline = Instant::now() + Duration::from_secs(10);
    while job.poll_writer_exit().unwrap().is_none() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        job.poll_writer_exit().unwrap().is_some(),
        "direct writer must exit while grandchild stays alive"
    );
    let accounting: job::object::BasicAccountingInformation =
        job::query_information_job_object(&job.job).unwrap();
    assert!(
        accounting.active_processes > 0,
        "orphaned grandchild PID {grandchild_pid} must remain contained in job"
    );
    if let Ok(pids) = job::query_information_job_object::<job::object::BasicProcessIdList>(&job.job)
    {
        assert!(
            pids.process_id_list.contains(&grandchild_pid),
            "orphaned grandchild PID {grandchild_pid} must remain contained in job: {:?}",
            pids.process_id_list
        );
    }
    publication.close_admission().unwrap();
    assert_eq!(
        publication.authorize(&session).err(),
        Some(crate::writer_lifecycle::PublicationError::IncompleteDrain)
    );

    job.stop_and_drain(Duration::from_secs(10)).unwrap();
    let after: job::object::BasicProcessIdList =
        job::query_information_job_object(&job.job).unwrap();
    assert!(after.process_id_list.is_empty());
    assert!(
        publication.authorize(&session).is_ok(),
        "IOCP drain must authorize publication after terminating grandchild"
    );
    drop((reader, job, publication));
    drop(session);
    drop(coordinator);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn job_rejects_create_breakaway_from_job() {
    use std::io::BufRead;
    let root = std::env::temp_dir().join(format!("tw2tg-breakaway-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir(&root).unwrap();
    let coordinator = crate::coordination::windows::WindowsCoordinator::new(&root).unwrap();
    let attempt = crate::AttemptIdentity::new("breakaway-job", 1).unwrap();
    let session =
        crate::ExecutionReservation::acquire(&coordinator, "breakaway-job", &root.join("archive"))
            .unwrap()
            .bind_existing_attempt(attempt.clone())
            .unwrap();
    let publication = crate::writer_lifecycle::PublicationOwner::for_session(&session);
    let identity = WindowsWriterIdentity::new(&root, &attempt, "sidecar").unwrap();
    let mut job = WindowsWriterJob::create_recorded(&root, identity).unwrap();
    publication
        .registration()
        .register_windows(&mut job)
        .unwrap();
    let executable = PathBuf::from(std::env::var_os("SystemRoot").unwrap())
        .join("System32")
        .join("WindowsPowerShell")
        .join("v1.0")
        .join("powershell.exe");
    start_test_keeper(&mut job, &executable).unwrap();
    let script = r#"
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class WinProc {
    [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)]
    public struct STARTUPINFO { public int cb; public string a; public string b; public string c; public int d; public int e; public int f; public int g; public int h; public int i; public int j; public int k; public short l; public short m; public IntPtr n; public IntPtr o; public IntPtr p; public IntPtr q; }
    [StructLayout(LayoutKind.Sequential)]
    public struct PROCESS_INFORMATION { public IntPtr hProcess; public IntPtr hThread; public int dwProcessId; public int dwThreadId; }
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
    public static extern bool CreateProcessW(string app, string cmd, IntPtr pa, IntPtr ta, bool inherit, uint flags, IntPtr env, string dir, ref STARTUPINFO si, out PROCESS_INFORMATION pi);
    [DllImport("kernel32.dll", SetLastError=true)]
    public static extern uint WaitForSingleObject(IntPtr handle, uint ms);
    [DllImport("kernel32.dll", SetLastError=true)]
    public static extern bool CloseHandle(IntPtr handle);
    public static string Probe(string exe) {
        STARTUPINFO si = new STARTUPINFO();
        si.cb = Marshal.SizeOf(si);
        PROCESS_INFORMATION pi1;
        bool ok1 = CreateProcessW(exe, "cmd.exe /c exit 0", IntPtr.Zero, IntPtr.Zero, false, 0x08000000, IntPtr.Zero, null, ref si, out pi1);
        int err1 = ok1 ? 0 : Marshal.GetLastWin32Error();
        if (ok1) { WaitForSingleObject(pi1.hProcess, 5000); CloseHandle(pi1.hProcess); CloseHandle(pi1.hThread); }
        PROCESS_INFORMATION pi2;
        bool ok2 = CreateProcessW(exe, "cmd.exe /c exit 0", IntPtr.Zero, IntPtr.Zero, false, 0x09000000, IntPtr.Zero, null, ref si, out pi2);
        int err2 = ok2 ? 0 : Marshal.GetLastWin32Error();
        if (ok2) { CloseHandle(pi2.hProcess); CloseHandle(pi2.hThread); }
        return ok1 + ":" + err1 + "|" + ok2 + ":" + err2;
    }
}
'@
[Console]::Out.WriteLine([WinProc]::Probe($env:ComSpec))
[Console]::Out.Flush()
"#;
    let (_stdin, stdout, stderr) = job
        .spawn_piped_with_environment(
            &executable,
            &["-NoProfile", "-NonInteractive", "-Command", script],
            &[],
            &[],
        )
        .unwrap();
    let mut reader = std::io::BufReader::new(stdout);
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    if line.trim().is_empty() {
        let mut err_reader = std::io::BufReader::new(stderr);
        let mut err_text = String::new();
        std::io::Read::read_to_string(&mut err_reader, &mut err_text).unwrap();
        panic!("breakaway probe produced empty stdout; stderr: {err_text}");
    }
    assert_eq!(
        line.trim(),
        "True:0|False:5",
        "expected normal child spawn to succeed and CREATE_BREAKAWAY_FROM_JOB to fail with ERROR_ACCESS_DENIED (5)"
    );
    publication.close_admission().unwrap();
    job.stop_and_drain(Duration::from_secs(10)).unwrap();
    assert!(publication.authorize(&session).is_ok());
    drop((reader, job, publication));
    drop(session);
    drop(coordinator);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn recover_production_attempt_mints_verified_drain_after_crash() {
    let root = std::env::temp_dir().join(format!("tw2tg-recover-attempt-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir(&root).unwrap();
    let mut owner = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "windows_containment::tests::crash_owner_probe"])
        .env("TW2TG_KEEPER_PROBE_ROOT", &root)
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while !root.join("ready").exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    let ready = root.join("ready").exists();
    owner.kill().unwrap();
    owner.wait().unwrap();
    assert!(ready, "owner never established keeper");

    let coordinator = crate::coordination::windows::WindowsCoordinator::new(&root).unwrap();
    let attempt = crate::AttemptIdentity::new("crash-owner-probe", 1).unwrap();
    let destination = root.join("archive").join("123");
    let session =
        crate::ExecutionReservation::acquire(&coordinator, "crash-owner-probe", &destination)
            .unwrap()
            .bind_existing_attempt(attempt.clone())
            .unwrap();
    let binding = session.recovery_drain_binding(&root);
    let evidence =
        WindowsWriterJob::recover_production_attempt(&root, binding, Duration::from_secs(10))
            .expect("recovery must drain leftover job via IOCP");

    let journal = crate::writer_lifecycle::RecoveryJournalIdentity::new(
        &attempt,
        &destination,
        Path::new("Tweets/123"),
        &root,
        crate::writer_lifecycle::RecoveryJournalPhase::Prepared,
    );
    let permit = crate::writer_lifecycle::authorize_prepared_recovery(&session, evidence, journal)
        .expect("verified Windows drain must authorize prepared recovery");
    assert_eq!(permit.destination(), destination.as_path());
    drop(permit);
    drop(session);
    drop(coordinator);
    std::fs::remove_dir_all(root).unwrap();
}
