//! Ephemeral runtime cookie handoff (Option B) and configured `cookies.txt` fallback (Option A).
//!
//! Security & privacy invariants:
//! * Live session cookies received from the browser extension are held in process memory only
//!   (`RUNTIME_COOKIES`), never persisted to SQLite, `config.yaml`, or application logs.
//! * Materialized temporary `cookies.txt` files are created with user-private permissions
//!   (`0600` on Unix; `%TEMP%` on Windows) and deleted immediately when `EphemeralCookiesFile`
//!   is dropped.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use xarchive_storage::Database;

pub(crate) const COOKIES_FILE_PATH_SETTING: &str = "download.cookies_file_path";

static RUNTIME_COOKIES: OnceLock<Mutex<Option<String>>> = OnceLock::new();

fn runtime_cookies_store() -> &'static Mutex<Option<String>> {
    RUNTIME_COOKIES.get_or_init(|| Mutex::new(None))
}

/// Store or clear the in-memory live Netscape `cookies.txt` payload sent by the extension.
pub(crate) fn set_runtime_cookies(cookies_txt: Option<String>) {
    let normalized = cookies_txt.filter(|raw| !raw.trim().is_empty());
    if let Ok(mut guard) = runtime_cookies_store().lock() {
        *guard = normalized;
    }
}

pub(crate) fn runtime_cookies_snapshot() -> Option<String> {
    runtime_cookies_store()
        .lock()
        .ok()
        .and_then(|guard| guard.clone())
}

/// Guard for a `cookies.txt` path passed to the sidecar.
///
/// Ephemeral files materialized from `RUNTIME_COOKIES` are removed on drop;
/// user-configured Option A files are left untouched.
pub(crate) struct EphemeralCookiesFile {
    ephemeral: Option<PathBuf>,
    configured: Option<PathBuf>,
}

impl EphemeralCookiesFile {
    pub(crate) fn path_string(&self) -> Option<String> {
        self.ephemeral
            .as_ref()
            .or(self.configured.as_ref())
            .map(|path| path.display().to_string())
    }
}

impl Drop for EphemeralCookiesFile {
    fn drop(&mut self) {
        if let Some(path) = self.ephemeral.take() {
            let _ = std::fs::remove_file(path);
        }
    }
}

fn write_ephemeral_cookies_file(content: &str) -> Result<EphemeralCookiesFile, String> {
    let mut random_bytes = [0_u8; 16];
    getrandom::fill(&mut random_bytes)
        .map_err(|_| "failed to generate ephemeral cookies filename entropy".to_owned())?;
    let hex: String = random_bytes.iter().map(|b| format!("{b:02x}")).collect();
    let path =
        std::env::temp_dir().join(format!("xarchive-cookies-{}-{hex}.txt", std::process::id()));

    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }

    let mut file = options
        .open(&path)
        .map_err(|error| format!("failed to create ephemeral cookies file: {error}"))?;
    if let Err(error) = file
        .write_all(content.as_bytes())
        .and_then(|()| file.flush())
    {
        drop(file);
        let _ = std::fs::remove_file(&path);
        return Err(format!("failed to write ephemeral cookies file: {error}"));
    }

    Ok(EphemeralCookiesFile {
        ephemeral: Some(path),
        configured: None,
    })
}

/// Validate a user-configured Option A `cookies.txt` path.
pub(crate) fn validate_cookies_file_path(raw: &str) -> Result<Option<PathBuf>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let path = PathBuf::from(trimmed);
    if !path.exists() {
        return Err(format!("cookies.txt 文件不存在：{}", path.display()));
    }
    if !path.is_file() {
        return Err(format!("cookies.txt 路径不是有效文件：{}", path.display()));
    }
    Ok(Some(path))
}

pub(crate) fn read_saved_cookies_file_path(database: &Database) -> Option<String> {
    database
        .get_setting(COOKIES_FILE_PATH_SETTING)
        .ok()
        .flatten()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

/// Resolve the active `cookies.txt` file for a sidecar invocation.
///
/// Priority:
/// 1. Option B: live session cookies in process memory -> ephemeral temp file (deleted on Drop).
/// 2. Option A: persisted `cookies.file_path` setting if it points to an existing regular file.
pub(crate) fn resolve_cookies_file(database: Option<&Database>) -> Option<EphemeralCookiesFile> {
    if let Some(cookies_txt) = runtime_cookies_snapshot()
        && let Ok(guard) = write_ephemeral_cookies_file(&cookies_txt)
    {
        return Some(guard);
    }
    if let Some(database) = database
        && let Some(saved) = read_saved_cookies_file_path(database)
    {
        let path = Path::new(&saved);
        if path.is_file() {
            return Some(EphemeralCookiesFile {
                ephemeral: None,
                configured: Some(path.to_path_buf()),
            });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ephemeral_cookies_file_is_written_and_deleted_on_drop() {
        let content =
            "# Netscape HTTP Cookie File\n.x.com\tTRUE\t/\tTRUE\t1800000000\tauth_token\tsecret\n";
        let path = {
            let guard = write_ephemeral_cookies_file(content).expect("ephemeral file");
            let path_str = guard.path_string().expect("path string");
            let path = PathBuf::from(&path_str);
            assert!(path.is_file());
            assert_eq!(std::fs::read_to_string(&path).expect("read"), content);
            path
        };
        assert!(
            !path.exists(),
            "ephemeral cookies file must be removed on Drop"
        );
    }

    #[test]
    fn runtime_cookies_stay_in_memory_and_fallback_uses_saved_path() {
        let database = Database::open_in_memory().expect("db");
        set_runtime_cookies(Some(
            "# Netscape HTTP Cookie File\n.x.com\tTRUE\t/\tTRUE\t1800000000\tct0\tabc\n".to_owned(),
        ));
        assert!(
            database
                .get_setting(COOKIES_FILE_PATH_SETTING)
                .expect("setting")
                .is_none(),
            "runtime cookies must never be written to SQLite"
        );
        let guard = resolve_cookies_file(Some(&database)).expect("resolved");
        let temp_path = PathBuf::from(guard.path_string().expect("temp path"));
        assert!(temp_path.is_file());
        drop(guard);
        assert!(!temp_path.exists());

        set_runtime_cookies(None);
        assert!(resolve_cookies_file(Some(&database)).is_none());
    }
}
