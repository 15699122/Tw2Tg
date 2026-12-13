use super::{DesktopTransportServer, is_managed_manifest};
use std::{
    fs::OpenOptions,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use xarchive_protocol::{BrowserRequest, BrowserResponse, PROTOCOL_VERSION};

fn set_synthetic_key_write_denied(path: &str, denied: bool) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    let script = r#"
$ErrorActionPreference='Stop'
$rights=[Security.AccessControl.RegistryRights]::ReadPermissions -bor [Security.AccessControl.RegistryRights]::ChangePermissions
$key=[Microsoft.Win32.Registry]::CurrentUser.OpenSubKey($env:XARCHIVE_TEST_KEY,[Microsoft.Win32.RegistryKeyPermissionCheck]::ReadWriteSubTree,$rights)
if($null -eq $key){throw 'test key missing'}
try {
 $acl=$key.GetAccessControl()
 $sid=[Security.Principal.WindowsIdentity]::GetCurrent().User
 $rule=[Security.AccessControl.RegistryAccessRule]::new($sid,[Security.AccessControl.RegistryRights]::SetValue,[Security.AccessControl.InheritanceFlags]::None,[Security.AccessControl.PropagationFlags]::None,[Security.AccessControl.AccessControlType]::Deny)
 if($env:XARCHIVE_TEST_DENY -eq '1'){$acl.AddAccessRule($rule)}else{$acl.RemoveAccessRuleSpecific($rule)}
 $key.SetAccessControl($acl)
} finally { $key.Dispose() }
"#;
    let output = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("XARCHIVE_TEST_KEY", path)
        .env("XARCHIVE_TEST_DENY", if denied { "1" } else { "0" })
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .output()?;
    if !output.status.success() {
        return Err(std::io::Error::other(format!(
            "test ACL setup failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    Ok(())
}

#[test]
fn registration_requires_the_fixed_extension_identity() {
    for origins in [
        serde_json::json!([]),
        serde_json::json!(["chrome-extension://other/"]),
        serde_json::json!([super::ALLOWED_ORIGIN, "chrome-extension://other/"]),
    ] {
        assert!(!super::has_fixed_extension_origin(
            &serde_json::json!({"allowed_origins":origins})
        ));
    }
    assert!(super::has_fixed_extension_origin(
        &serde_json::json!({"allowed_origins":[super::ALLOWED_ORIGIN]})
    ));
}

#[test]
fn accepts_only_the_xarchive_managed_manifest_path() {
    assert!(is_managed_manifest(
        r"C:\Users\Ada\AppData\Local\XArchive\native-host\com.tw2tg.xarchive.json",
        Path::new(r"c:\users\ada\appdata\local\xarchive\native-host\com.tw2tg.xarchive.json")
    ));
    assert!(!is_managed_manifest(
        r"C:\Other\host.json",
        Path::new(r"C:\Users\Ada\AppData\Local\XArchive\native-host\com.tw2tg.xarchive.json")
    ));
}

#[test]
fn registration_from_another_portable_package_is_not_current() {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("xarchive-host-identity-{unique}"));
    let previous = root.join("previous").join(super::HOST_EXECUTABLE_FILE);
    let current = root.join("current").join(super::HOST_EXECUTABLE_FILE);
    std::fs::create_dir_all(previous.parent().unwrap()).unwrap();
    std::fs::create_dir_all(current.parent().unwrap()).unwrap();
    std::fs::write(&previous, b"identical synthetic binary").unwrap();
    std::fs::write(&current, b"identical synthetic binary").unwrap();
    let manifest = root.join("host.json");
    std::fs::write(
        &manifest,
        serde_json::to_vec(&serde_json::json!({
            "name": super::HOST_NAME,
            "type": "stdio",
            "path": previous,
            "allowed_origins": [super::ALLOWED_ORIGIN],
        }))
        .unwrap(),
    )
    .unwrap();
    assert!(!super::registered_manifest_is_usable(&manifest, &current));
    let mut contents: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
    contents["path"] = serde_json::json!(current);
    std::fs::write(&manifest, serde_json::to_vec(&contents).unwrap()).unwrap();
    assert!(super::registered_manifest_is_usable(&manifest, &current));
    assert!(!super::registered_manifest_is_usable(
        &manifest,
        &root.join("missing.exe")
    ));
    let alias = PathBuf::from(current.to_str().unwrap().to_uppercase());
    assert!(super::registered_manifest_is_usable(&manifest, &alias));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn isolated_registry_register_repair_and_unregister() {
    use winreg::{RegKey, enums::HKEY_CURRENT_USER};
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let key_name = format!(
        r"Software\XArchiveValidation-{}-{unique}",
        std::process::id()
    );
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (registry, disposition) = hkcu.create_subkey(&key_name).unwrap();
    assert_eq!(disposition, winreg::enums::REG_CREATED_NEW_KEY);
    struct Cleanup(String);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = RegKey::predef(HKEY_CURRENT_USER).delete_subkey_all(&self.0);
        }
    }
    let _cleanup = Cleanup(key_name);
    let root = std::env::temp_dir().join(format!("xarchive-host-registry-{unique}"));
    let previous = root.join("previous");
    let current = root.join("current");
    for package in [&previous, &current] {
        let host_dir = package.join("native-host");
        std::fs::create_dir_all(&host_dir).unwrap();
        std::fs::write(host_dir.join(super::HOST_EXECUTABLE_FILE), b"synthetic").unwrap();
        std::fs::write(
            host_dir.join(super::HOST_MANIFEST_FILE),
            serde_json::to_vec(&serde_json::json!({
                "name": super::HOST_NAME,
                "type": "stdio",
                "path": "staging-path",
                "allowed_origins": [super::ALLOWED_ORIGIN],
            }))
            .unwrap(),
        )
        .unwrap();
    }
    let target = root.join("managed").join(super::HOST_MANIFEST_FILE);
    let keys = [("Edge", "Edge"), ("Chrome", "Chrome")];
    super::register_or_repair_at(&previous, || Ok(target.clone()), &registry, &keys).unwrap();
    for (_, base) in keys {
        let key = registry
            .open_subkey(format!(r"{base}\{}", super::HOST_NAME))
            .unwrap();
        assert_eq!(
            key.get_value::<String, _>("").unwrap(),
            target.display().to_string()
        );
    }
    assert!(super::native_host_registered_at(
        &previous, &target, &registry, &keys
    ));
    assert!(!super::native_host_registered_at(
        &current, &target, &registry, &keys
    ));

    // Simulate an external removal after the writable keys were opened.
    let before_removed_key = std::fs::read(&target).unwrap();
    let chrome_path = format!(r"Chrome\{}", super::HOST_NAME);
    let removed_key_result = super::register_or_repair_at_inner(
        &current,
        || Ok(target.clone()),
        &registry,
        &keys,
        || registry.delete_subkey_all(&chrome_path).unwrap(),
    );
    assert!(
        removed_key_result.is_err(),
        "deleted key must reject repair"
    );
    assert_eq!(
        std::fs::read(&target).unwrap(),
        before_removed_key,
        "failed repair must preserve the prior manifest"
    );
    let (restored, _) = registry.create_subkey(&chrome_path).unwrap();
    restored
        .set_value("", &target.display().to_string())
        .unwrap();
    drop(restored);

    // Delete the second key after preflight and verify the first is restored.
    let interrupted_unregister = super::unregister_at_inner(&target, &registry, &keys, || {
        registry.delete_subkey_all(&chrome_path).unwrap();
    });
    assert!(interrupted_unregister.is_err());
    let edge = registry
        .open_subkey(format!(r"Edge\{}", super::HOST_NAME))
        .unwrap();
    assert_eq!(
        edge.get_value::<String, _>("").unwrap(),
        target.display().to_string()
    );
    drop(edge);
    let (restored, _) = registry.create_subkey(&chrome_path).unwrap();
    restored
        .set_value("", &target.display().to_string())
        .unwrap();
    drop(restored);

    // A failed manifest replacement must undo newly created registry values.
    use std::os::windows::fs::OpenOptionsExt;
    let reader = OpenOptions::new()
        .read(true)
        .share_mode(0x1 | 0x2)
        .open(&target)
        .unwrap();
    let fresh_keys = [("Edge", "FreshEdge"), ("Chrome", "FreshChrome")];
    let failed_activation =
        super::register_or_repair_at(&current, || Ok(target.clone()), &registry, &fresh_keys);
    drop(reader);
    assert!(failed_activation.is_err());
    assert_eq!(std::fs::read(&target).unwrap(), before_removed_key);
    for (_, base) in fresh_keys {
        let key = registry
            .open_subkey(format!(r"{base}\{}", super::HOST_NAME))
            .unwrap();
        assert!(
            key.get_value::<String, _>("").is_err(),
            "new registry value must be rolled back"
        );
    }

    // Pause a real repair after staging, then try another repair and unregister.
    let (a_ready_tx, a_ready_rx) = std::sync::mpsc::channel();
    let (a_go_tx, a_go_rx) = std::sync::mpsc::channel();
    let (a_result, remove_result, b_result, unregister_result, child) =
        std::thread::scope(|scope| {
            let key_name = &_cleanup.0;
            let target_ref = &target;
            let current_ref = &current;
            let keys_ref = &keys;
            let a = scope.spawn(move || {
                let user = RegKey::predef(HKEY_CURRENT_USER)
                    .open_subkey_with_flags(
                        key_name,
                        winreg::enums::KEY_READ | winreg::enums::KEY_WRITE,
                    )
                    .unwrap();
                super::register_or_repair_at_inner(
                    current_ref,
                    || Ok(target_ref.clone()),
                    &user,
                    keys_ref,
                    || {
                        a_ready_tx.send(()).unwrap();
                        a_go_rx.recv().unwrap();
                    },
                )
            });
            a_ready_rx.recv().unwrap();
            let remove_result =
                std::fs::remove_file(target.parent().unwrap().join("registration.lock"));
            let b_result =
                super::register_or_repair_at(&previous, || Ok(target.clone()), &registry, &keys);
            let unregister_result = super::unregister_at(&target, &registry, &keys);
            let child = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "windows_transport::tests::registration_lock_child",
                ])
                .env("XARCHIVE_TEST_REGISTRATION_LOCK", &target)
                .output()
                .unwrap();
            a_go_tx.send(()).unwrap();
            (
                a.join().unwrap(),
                remove_result,
                b_result,
                unregister_result,
                child,
            )
        });
    assert!(
        remove_result.is_err(),
        "active registration lock must not be replaceable"
    );
    assert!(a_result.is_ok());
    assert!(b_result.is_err(), "concurrent repair must be refused");
    assert!(
        unregister_result.is_err(),
        "concurrent unregister must be refused"
    );
    assert!(
        child.status.success(),
        "separate process must observe the lock: {}",
        String::from_utf8_lossy(&child.stdout)
    );
    assert!(String::from_utf8_lossy(&child.stdout).contains("1 passed"));
    assert!(super::native_host_registered_at(
        &current, &target, &registry, &keys
    ));
    super::register_or_repair_at(&previous, || Ok(target.clone()), &registry, &keys).unwrap();

    let chrome_path = format!(r"Chrome\{}", super::HOST_NAME);
    let edge_path = format!(r"Edge\{}", super::HOST_NAME);
    struct RestoreAcl {
        key: String,
        active: bool,
    }
    impl Drop for RestoreAcl {
        fn drop(&mut self) {
            if self.active {
                let _ = set_synthetic_key_write_denied(&self.key, false);
            }
        }
    }
    let acl_key = format!(r"{}\{}", _cleanup.0, chrome_path);
    let mut restore_acl = RestoreAcl {
        key: acl_key,
        active: true,
    };
    set_synthetic_key_write_denied(&restore_acl.key, true).unwrap();
    assert!(registry.open_subkey(&chrome_path).is_ok());
    assert_eq!(
        registry
            .open_subkey_with_flags(
                &chrome_path,
                winreg::enums::KEY_READ | winreg::enums::KEY_WRITE
            )
            .unwrap_err()
            .raw_os_error(),
        Some(5)
    );
    let manifest_before_denial = std::fs::read(&target).unwrap();
    let denied = super::register_or_repair_at(&current, || Ok(target.clone()), &registry, &keys);
    let manifest_after_denial = std::fs::read(&target).unwrap();
    let denied_unregister = super::unregister_at(&target, &registry, &keys);
    let edge_after_denial = registry
        .open_subkey(&edge_path)
        .unwrap()
        .get_value::<String, _>("");
    set_synthetic_key_write_denied(&restore_acl.key, false).unwrap();
    restore_acl.active = false;
    assert!(denied.is_err(), "denied browser key must reject repair");
    assert!(
        denied_unregister.is_err(),
        "denied browser key must reject unregister"
    );
    assert_eq!(
        edge_after_denial.unwrap(),
        target.display().to_string(),
        "failed unregister must preserve earlier browser registration"
    );
    assert_eq!(manifest_after_denial, manifest_before_denial);
    // A reader can allow writes while denying replacement. Repair must not
    // fall back to modifying the managed manifest in place in that case.
    let reader = OpenOptions::new()
        .read(true)
        .share_mode(0x1 | 0x2) // FILE_SHARE_READ | FILE_SHARE_WRITE
        .open(&target)
        .unwrap();
    let before_locked_repair = std::fs::read(&target).unwrap();
    let locked_repair =
        super::register_or_repair_at(&current, || Ok(target.clone()), &registry, &keys);
    drop(reader);
    assert!(
        locked_repair.is_err(),
        "replacement-denied repair must fail"
    );
    assert_eq!(std::fs::read(&target).unwrap(), before_locked_repair);
    let chrome = registry
        .open_subkey_with_flags(
            &chrome_path,
            winreg::enums::KEY_READ | winreg::enums::KEY_WRITE,
        )
        .unwrap();
    chrome.set_value("", &"foreign-manifest").unwrap();
    let manifest_before = std::fs::read(&target).unwrap();
    assert!(
        super::register_or_repair_at(&current, || Ok(target.clone()), &registry, &keys).is_err()
    );
    assert_eq!(std::fs::read(&target).unwrap(), manifest_before);
    assert!(super::unregister_at(&target, &registry, &keys).is_err());
    let edge = registry.open_subkey(&edge_path).unwrap();
    assert_eq!(
        edge.get_value::<String, _>("").unwrap(),
        target.display().to_string()
    );
    chrome.set_value("", &target.display().to_string()).unwrap();
    drop((chrome, edge));

    super::register_or_repair_at(&current, || Ok(target.clone()), &registry, &keys).unwrap();
    for (_, base) in keys {
        let key = registry
            .open_subkey(format!(r"{base}\{}", super::HOST_NAME))
            .unwrap();
        assert_eq!(
            key.get_value::<String, _>("").unwrap(),
            target.display().to_string()
        );
    }
    assert!(super::native_host_registered_at(
        &current, &target, &registry, &keys
    ));
    assert!(!super::native_host_registered_at(
        &previous, &target, &registry, &keys
    ));
    super::unregister_at(&target, &registry, &keys).unwrap();
    assert!(!super::native_host_registered_at(
        &current, &target, &registry, &keys
    ));
    for (_, base) in keys {
        let key = registry
            .open_subkey(format!(r"{base}\{}", super::HOST_NAME))
            .unwrap();
        assert!(key.get_value::<String, _>("").is_err());
    }
    drop(registry);
    hkcu.delete_subkey_all(&_cleanup.0).unwrap();
    assert!(hkcu.open_subkey(&_cleanup.0).is_err());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn registration_lock_child() {
    if let Some(target) = std::env::var_os("XARCHIVE_TEST_REGISTRATION_LOCK") {
        assert!(super::registration_lock(Path::new(&target)).is_err());
    }
}

#[test]
fn registration_lock_cannot_be_removed_while_held() {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!("host-lock-{}-{unique}", std::process::id()));
    let target = root.join("manifest.json");
    let guard = super::registration_lock(&target).unwrap();
    let lock_path = root.join("registration.lock");
    assert!(std::fs::remove_file(&lock_path).is_err());
    assert!(super::registration_lock(&target).is_err());
    drop(guard);
    std::fs::remove_file(&lock_path).unwrap();
    std::fs::remove_dir(&root).unwrap();
}

#[test]
fn pipe_bootstrap_and_stalled_client_shutdown() {
    use std::sync::Arc;
    use std::time::{Duration, Instant};
    use xarchive_native_host::{read_json, write_json};
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("xarchive-bootstrap-{unique}"));
    std::fs::create_dir_all(&root).unwrap();
    let database = root.join("archive.sqlite3");
    let endpoint = PathBuf::from(format!(r"\\.\pipe\xarchive-bootstrap-{unique}"));
    let mut executor = crate::executor::ExecutorRuntime::new(database.clone());
    let pairing = Arc::new(crate::browser_pairing::PairingCoordinator::new(45678).unwrap());
    let server = DesktopTransportServer::start_with_pairing(
        executor.service(),
        database,
        endpoint.clone(),
        Some(pairing.clone()),
        xarchive_storage::BatchOutputSettings::default(),
        false,
        crate::executor::ToolCompatibility::default(),
    )
    .unwrap();
    assert!(
        DesktopTransportServer::start_with_pairing(
            executor.service(),
            root.join("other.sqlite3"),
            endpoint.clone(),
            None,
            xarchive_storage::BatchOutputSettings::default(),
            false,
            crate::executor::ToolCompatibility::default(),
        )
        .is_err()
    );
    {
        let mut client =
            xarchive_native_host::windows_pipe::BoundedPipe::connect(&endpoint).unwrap();
        write_json(&mut client, &serde_json::json!({"protocol_version":1,"message_type":"bootstrap","request_id":"win-bootstrap"})).unwrap();
        let response: xarchive_protocol::BrowserPairingResponse =
            read_json(&mut client).unwrap().unwrap();
        match response {
            xarchive_protocol::BrowserPairingResponse::Bootstrap {
                ticket,
                port,
                request_id,
                ..
            } => {
                assert_eq!(port, 45678);
                assert_eq!(request_id, "win-bootstrap");
                assert!(pairing.consume(&ticket, crate::browser_pairing::EXTENSION_ORIGIN));
                assert!(!pairing.consume(&ticket, crate::browser_pairing::EXTENSION_ORIGIN));
            }
            other => panic!("unexpected bootstrap response: {other:?}"),
        }
    }
    let _stalled = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&endpoint)
        .unwrap();
    std::thread::sleep(Duration::from_millis(100));
    let start = Instant::now();
    drop(server);
    assert!(start.elapsed() < Duration::from_secs(1));
    executor.shutdown_in_place().unwrap();
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn named_pipe_serves_repeated_native_host_framed_requests() {
    use xarchive_native_host::{read_json, write_json};

    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock")
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "xarchive-pipe-test-{}-{unique}",
        std::process::id()
    ));
    std::fs::create_dir_all(&root).expect("create test root");
    let database_path = root.join("archive.sqlite3");
    let endpoint = PathBuf::from(format!(
        r"\\.\pipe\xarchive-e5-test-{}-{unique}",
        std::process::id()
    ));
    let mut executor = crate::executor::ExecutorRuntime::new(database_path.clone());
    let server = DesktopTransportServer::start_with_pairing(
        executor.service(),
        database_path,
        endpoint.clone(),
        None,
        xarchive_storage::BatchOutputSettings::default(),
        false,
        crate::executor::ToolCompatibility::default(),
    )
    .expect("start secured pipe server");

    for index in 0..2 {
        let mut client = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&endpoint)
            .expect("connect as current user");
        let request = BrowserRequest::QueryStatus {
            protocol_version: PROTOCOL_VERSION,
            request_id: format!("pipe-request-{index}"),
            tweet_ids: vec!["123".to_owned()],
        };
        write_json(&mut client, &request).expect("write framed request");
        let response: BrowserResponse = read_json(&mut client)
            .expect("read framed response")
            .expect("response is present");
        assert!(
            matches!(response, BrowserResponse::ArchiveStatusBatch { request_id, .. } if request_id == format!("pipe-request-{index}"))
        );
    }
    assert_eq!(server.session.browser_connection(), "connected");
    drop(server);
    executor.shutdown_in_place().expect("stop executor");
    std::fs::remove_dir_all(root).expect("remove test root");
}
