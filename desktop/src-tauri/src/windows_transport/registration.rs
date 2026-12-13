use std::path::{Path, PathBuf};

use serde_json::Value;
use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};

pub(super) const EDGE_HOSTS_KEY: &str = r"Software\Microsoft\Edge\NativeMessagingHosts";
pub(super) const CHROME_HOSTS_KEY: &str = r"Software\Google\Chrome\NativeMessagingHosts";
pub(super) const HOST_NAME: &str = "com.tw2tg.xarchive";
pub(super) const HOST_MANIFEST_FILE: &str = "com.tw2tg.xarchive.json";
pub(super) const HOST_EXECUTABLE_FILE: &str = "xarchive-native-host.exe";
pub(super) const ALLOWED_ORIGIN: &str = "chrome-extension://iaajefkoanbkleojofoadeakelihbjne/";

pub(super) fn has_fixed_extension_origin(manifest: &Value) -> bool {
    manifest
        .get("allowed_origins")
        .and_then(Value::as_array)
        .is_some_and(|origins| origins.len() == 1 && origins[0].as_str() == Some(ALLOWED_ORIGIN))
}

pub(super) fn registry_keys() -> [(&'static str, &'static str); 2] {
    [("Edge", EDGE_HOSTS_KEY), ("Chrome", CHROME_HOSTS_KEY)]
}

pub(super) fn registration_manifest_path() -> Result<PathBuf, String> {
    let local_app_data = std::env::var_os("LOCALAPPDATA")
        .ok_or_else(|| "LOCALAPPDATA is unavailable for the current user".to_owned())?;
    Ok(PathBuf::from(local_app_data)
        .join("XArchive")
        .join("native-host")
        .join(HOST_MANIFEST_FILE))
}

pub(super) fn read_host_manifest(path: &Path) -> Result<Value, String> {
    let bytes = std::fs::read(path).map_err(|error| {
        format!(
            "failed to read Native Host manifest {}: {error}",
            path.display()
        )
    })?;
    serde_json::from_slice(&bytes).map_err(|error| format!("invalid Native Host manifest: {error}"))
}

pub(super) fn is_managed_manifest(path: &str, expected: &Path) -> bool {
    Path::new(path)
        .to_string_lossy()
        .eq_ignore_ascii_case(&expected.to_string_lossy())
}

pub(crate) fn native_host_registered(portable_root: &Path) -> Result<bool, String> {
    let expected = registration_manifest_path()?;
    Ok(native_host_registered_at(
        portable_root,
        &expected,
        &RegKey::predef(HKEY_CURRENT_USER),
        &registry_keys(),
    ))
}

pub(super) fn native_host_registered_at(
    portable_root: &Path,
    expected: &Path,
    current_user: &RegKey,
    keys: &[(&str, &str)],
) -> bool {
    let current_host = portable_root.join("native-host").join(HOST_EXECUTABLE_FILE);
    for (_, base) in keys {
        let key_path = format!(r"{base}\{HOST_NAME}");
        if let Ok(key) = current_user.open_subkey_with_flags(key_path, KEY_READ)
            && let Ok(value) = key.get_value::<String, _>("")
            && is_managed_manifest(&value, expected)
            && expected.is_file()
            && registered_manifest_is_usable(expected, &current_host)
        {
            return true;
        }
    }
    false
}

pub(super) fn registered_manifest_is_usable(path: &Path, current_host: &Path) -> bool {
    let Ok(manifest) = read_host_manifest(path) else {
        return false;
    };
    manifest.get("name").and_then(Value::as_str) == Some(HOST_NAME)
        && manifest.get("type").and_then(Value::as_str) == Some("stdio")
        && has_fixed_extension_origin(&manifest)
        && manifest
            .get("path")
            .and_then(Value::as_str)
            .is_some_and(|host| {
                let (Ok(registered), Ok(current)) =
                    (std::fs::File::open(host), std::fs::File::open(current_host))
                else {
                    return false;
                };
                registered.metadata().is_ok_and(|m| m.is_file())
                    && current.metadata().is_ok_and(|m| m.is_file())
                    && matches!(
                        (fs_id::FileID::new(&registered), fs_id::FileID::new(&current)),
                        (Ok(registered_id), Ok(current_id)) if registered_id == current_id
                    )
            })
}

pub(super) fn validate_registration_key(
    key: &RegKey,
    browser: &str,
    target: &Path,
) -> Result<(), String> {
    match key.get_value::<String, _>("") {
        Ok(existing) if !is_managed_manifest(&existing, target) => Err(format!(
            "refusing to overwrite an unknown {browser} Native Host registration: {existing}"
        )),
        Err(_) if key.enum_values().next().is_some() || key.enum_keys().next().is_some() => Err(
            format!("refusing to modify an unrecognized {browser} Native Host registry key"),
        ),
        _ => Ok(()),
    }
}

pub(crate) fn register_or_repair(portable_root: &Path) -> Result<(), String> {
    register_or_repair_at(
        portable_root,
        registration_manifest_path,
        &RegKey::predef(HKEY_CURRENT_USER),
        &registry_keys(),
    )
}

pub(super) fn registration_lock(target: &Path) -> Result<std::fs::File, String> {
    use std::os::windows::fs::OpenOptionsExt;
    let parent = target
        .parent()
        .ok_or_else(|| "invalid Native Host manifest path".to_owned())?;
    std::fs::create_dir_all(parent)
        .map_err(|error| format!("failed to create per-user Native Host directory: {error}"))?;
    let lock = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .share_mode(0x1 | 0x2) // FILE_SHARE_READ | FILE_SHARE_WRITE, without delete sharing
        .open(parent.join("registration.lock"))
        .map_err(|error| format!("failed to open Native Host registration lock: {error}"))?;
    lock.try_lock()
        .map_err(|error| format!("Native Host registration is busy or unavailable: {error}"))?;
    Ok(lock)
}

pub(super) fn register_or_repair_at(
    portable_root: &Path,
    target_path: impl FnOnce() -> Result<PathBuf, String>,
    current_user: &RegKey,
    registry: &[(&str, &str)],
) -> Result<(), String> {
    register_or_repair_at_inner(portable_root, target_path, current_user, registry, || {})
}

pub(super) fn register_or_repair_at_inner(
    portable_root: &Path,
    target_path: impl FnOnce() -> Result<PathBuf, String>,
    current_user: &RegKey,
    registry: &[(&str, &str)],
    before_activate: impl FnOnce(),
) -> Result<(), String> {
    let source_manifest = portable_root.join("native-host").join(HOST_MANIFEST_FILE);
    let host_executable = portable_root.join("native-host").join(HOST_EXECUTABLE_FILE);
    if !host_executable.is_file() {
        return Err(format!(
            "Full package Native Host executable is missing: {}",
            host_executable.display()
        ));
    }
    let mut manifest = read_host_manifest(&source_manifest)?;
    if manifest.get("name").and_then(Value::as_str) != Some(HOST_NAME)
        || manifest.get("type").and_then(Value::as_str) != Some("stdio")
        || !has_fixed_extension_origin(&manifest)
    {
        return Err(
            "bundled Native Host manifest does not match XArchive's registration contract"
                .to_owned(),
        );
    }
    manifest["path"] = Value::String(host_executable.display().to_string());

    let target = target_path()?;
    let _registration_lock = registration_lock(&target)?;
    if target.exists() {
        let current = read_host_manifest(&target)?;
        if current.get("name").and_then(Value::as_str) != Some(HOST_NAME)
            || current.get("allowed_origins") != manifest.get("allowed_origins")
        {
            return Err(format!(
                "refusing to replace an unknown manifest at {}",
                target.display()
            ));
        }
    }

    let mut keys = Vec::new();
    for (browser, base) in registry {
        let key_path = format!(r"{base}\{HOST_NAME}");
        if let Ok(key) = current_user.open_subkey_with_flags(&key_path, KEY_READ) {
            validate_registration_key(&key, browser, &target)?;
        }
        keys.push((browser, key_path));
    }

    // Acquire every writable key before changing the managed manifest. If a
    // browser key is denied, the existing installation keeps its old host.
    let mut writable_keys = Vec::new();
    for (browser, key_path) in keys {
        let (key, _) = current_user
            .create_subkey(&key_path)
            .map_err(|error| format!("failed to register Native Host for {browser}: {error}"))?;
        validate_registration_key(&key, browser, &target)?;
        let previous = match key.get_raw_value("") {
            Ok(value) => Some(value),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(format!("failed to read {browser} registration: {error}")),
        };
        writable_keys.push((browser, key, previous));
    }

    let json = serde_json::to_vec_pretty(&manifest).map_err(|error| error.to_string())?;
    let temporary = target.with_extension("json.tmp");
    std::fs::write(&temporary, json)
        .map_err(|error| format!("failed to write Native Host manifest: {error}"))?;
    before_activate();
    let mut updated = 0;
    let result = (|| {
        for (browser, key, _) in &writable_keys {
            key.set_value("", &target.display().to_string())
                .map_err(|error| {
                    format!("failed to register Native Host for {browser}: {error}")
                })?;
            updated += 1;
        }
        std::fs::rename(&temporary, &target)
            .map_err(|error| format!("failed to activate Native Host manifest: {error}"))?;
        Ok(())
    })();
    if let Err(error) = result {
        let mut rollback_errors = Vec::new();
        for (browser, key, previous) in writable_keys[..updated].iter().rev() {
            let restored = match previous {
                Some(value) => key.set_raw_value("", value),
                None => key.delete_value(""),
            };
            if let Err(restore_error) = restored {
                rollback_errors.push(format!("{browser}: {restore_error}"));
            }
        }
        return if rollback_errors.is_empty() {
            Err(error)
        } else {
            Err(format!(
                "{error}; registry rollback failed: {}",
                rollback_errors.join(", ")
            ))
        };
    }
    Ok(())
}

pub(crate) fn unregister() -> Result<(), String> {
    let expected = registration_manifest_path()?;
    unregister_at(
        &expected,
        &RegKey::predef(HKEY_CURRENT_USER),
        &registry_keys(),
    )
}

pub(super) fn unregister_at(
    expected: &Path,
    current_user: &RegKey,
    registry: &[(&str, &str)],
) -> Result<(), String> {
    unregister_at_inner(expected, current_user, registry, || {})
}

pub(super) fn unregister_at_inner(
    expected: &Path,
    current_user: &RegKey,
    registry: &[(&str, &str)],
    before_delete: impl FnOnce(),
) -> Result<(), String> {
    let _registration_lock = registration_lock(expected)?;
    let mut registered_keys = Vec::new();
    for (browser, base) in registry {
        let key_path = format!(r"{base}\{HOST_NAME}");
        let key = match current_user.open_subkey_with_flags(&key_path, KEY_READ) {
            Ok(key) => key,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("failed to read {browser} registration: {error}")),
        };
        let current = match key.get_value::<String, _>("") {
            Ok(value) => value,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("failed to read {browser} registration: {error}")),
        };
        if !is_managed_manifest(&current, expected) {
            return Err(format!(
                "refusing to remove an unknown {browser} Native Host registration: {current}"
            ));
        }
        registered_keys.push((browser, key_path));
    }
    let mut writable_keys = Vec::new();
    for (browser, key_path) in registered_keys {
        let key = current_user
            .open_subkey_with_flags(key_path, KEY_READ | KEY_WRITE)
            .map_err(|error| {
                format!("failed to open {browser} Native Host registration: {error}")
            })?;
        let current: String = key
            .get_value("")
            .map_err(|error| format!("failed to read {browser} registration: {error}"))?;
        if !is_managed_manifest(&current, expected) {
            return Err(format!(
                "refusing to remove an unknown {browser} Native Host registration: {current}"
            ));
        }
        let previous = key
            .get_raw_value("")
            .map_err(|error| format!("failed to read {browser} registration: {error}"))?;
        writable_keys.push((browser, key, previous));
    }
    before_delete();
    for (index, (browser, key, _)) in writable_keys.iter().enumerate() {
        if let Err(error) = key.delete_value("") {
            let mut rollback_errors = Vec::new();
            for (restored_browser, restored_key, previous) in writable_keys[..index].iter().rev() {
                if let Err(restore_error) = restored_key.set_raw_value("", previous) {
                    rollback_errors.push(format!("{restored_browser}: {restore_error}"));
                }
            }
            let message = format!("failed to unregister Native Host from {browser}: {error}");
            return if rollback_errors.is_empty() {
                Err(message)
            } else {
                Err(format!(
                    "{message}; registry rollback failed: {}",
                    rollback_errors.join(", ")
                ))
            };
        }
    }
    Ok(())
}
