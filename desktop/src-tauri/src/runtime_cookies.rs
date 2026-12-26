//! Ephemeral runtime cookie handoff (Option B) and configured `cookies.txt` fallback (Option A).
//!
//! Security & privacy invariants:
//! * Live session cookies received from the browser extension are held in process memory only
//!   (`RUNTIME_COOKIES`), never persisted to SQLite, `config.yaml`, or application logs.
//! * Materialized temporary `cookies.txt` files are created with user-private permissions
//!   (`0600` on Unix; `%TEMP%` on Windows) and deleted immediately when `EphemeralCookiesFile`
//!   is dropped.

use std::collections::{HashMap, VecDeque};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use xarchive_protocol::{
    BrowserDiscoveredCandidate, ExtractionMediaItem, ExtractionMediaType, ExtractionQuotedTweet,
    ExtractionResult,
};
use xarchive_storage::Database;

use crate::config::LogLevel;
use crate::logging::LogFile;

pub(crate) const COOKIES_FILE_PATH_SETTING: &str = "download.cookies_file_path";

static RUNTIME_COOKIES: OnceLock<Mutex<Option<String>>> = OnceLock::new();
static DIAGNOSTIC_LOG: OnceLock<Mutex<Option<LogFile>>> = OnceLock::new();
const DIRECT_MEDIA_CACHE_CAP: usize = 2000;

struct DirectMediaCache {
    map: HashMap<String, BrowserDiscoveredCandidate>,
    order: VecDeque<String>,
}

static DIRECT_MEDIA_CACHE: OnceLock<Mutex<DirectMediaCache>> = OnceLock::new();

fn direct_media_store() -> &'static Mutex<DirectMediaCache> {
    DIRECT_MEDIA_CACHE.get_or_init(|| {
        Mutex::new(DirectMediaCache {
            map: HashMap::new(),
            order: VecDeque::new(),
        })
    })
}

pub(crate) fn cache_discovered_media_candidates(candidates: &[BrowserDiscoveredCandidate]) {
    let Ok(mut store) = direct_media_store().lock() else {
        return;
    };
    for candidate in candidates {
        if candidate.media_urls.is_empty() && candidate.media_kind.is_none() {
            continue;
        }
        if !store.map.contains_key(&candidate.tweet_id) {
            while store.map.len() >= DIRECT_MEDIA_CACHE_CAP {
                if let Some(oldest) = store.order.pop_front() {
                    store.map.remove(&oldest);
                } else {
                    break;
                }
            }
            store.order.push_back(candidate.tweet_id.clone());
        }
        store
            .map
            .insert(candidate.tweet_id.clone(), candidate.clone());
    }
}

pub(crate) fn cached_candidate_media_kind(tweet_id: &str) -> Option<String> {
    let store = direct_media_store().lock().ok()?;
    let candidate = store.map.get(tweet_id)?;
    if let Some(kind) = candidate.media_kind.as_deref() {
        return Some(kind.to_owned());
    }
    if candidate.media_urls.is_empty() {
        return None;
    }
    let has_video = candidate
        .media_urls
        .iter()
        .any(|m| m.media_type == "video" || m.media_type == "animated_gif");
    Some(if has_video { "video" } else { "photo" }.to_owned())
}

fn infer_media_ext_and_mime(url: &str, media_type: &str) -> (&'static str, &'static str) {
    if media_type == "video" || media_type == "animated_gif" {
        return ("mp4", "video/mp4");
    }
    let lower = url.to_ascii_lowercase();
    if lower.contains("format=png") || lower.contains(".png") {
        ("png", "image/png")
    } else if lower.contains("format=webp") || lower.contains(".webp") {
        ("webp", "image/webp")
    } else {
        ("jpg", "image/jpeg")
    }
}

pub(crate) fn take_direct_extraction(tweet_id: &str) -> Option<ExtractionResult> {
    let candidate = {
        let mut store = direct_media_store().lock().ok()?;
        store.map.remove(tweet_id)?
    };
    // Require complete tweet text and per-item media_id so bypass never drops
    // tweet metadata or breaks 403 refresh collection identity matching.
    if candidate.media_urls.is_empty() || candidate.text.is_none() {
        return None;
    }
    let mut media = Vec::with_capacity(candidate.media_urls.len());
    for item in &candidate.media_urls {
        let media_id = item.media_id.as_ref().filter(|id| !id.trim().is_empty())?;
        if !item.url.starts_with("https://pbs.twimg.com/")
            && !item.url.starts_with("https://video.twimg.com/")
        {
            return None;
        }
        let (ext, mime) = infer_media_ext_and_mime(&item.url, &item.media_type);
        let media_type = match item.media_type.as_str() {
            "video" | "animated_gif" => ExtractionMediaType::Video,
            "photo" => ExtractionMediaType::Photo,
            _ => ExtractionMediaType::Unknown,
        };
        media.push(ExtractionMediaItem {
            index: item.index,
            media_id: Some(media_id.clone()),
            media_type,
            url: item.url.clone(),
            filename: format!("{}_{}.{}", candidate.tweet_id, item.index, ext),
            mime_type: Some(mime.to_owned()),
        });
    }
    let quoted_tweet = candidate.quoted_tweet.map(|quoted| ExtractionQuotedTweet {
        tweet_id: quoted.tweet_id,
        url: quoted.url,
        username: quoted.username,
        display_name: quoted.display_name,
        user_id: None,
        text: quoted.text,
        created_at: quoted.created_at,
        tweet_type: Some(quoted.tweet_type),
    });
    Some(ExtractionResult {
        tweet_id: candidate.tweet_id,
        url: candidate.url,
        tweet_type: candidate.tweet_type,
        text: candidate.text,
        username: candidate.username,
        display_name: candidate.display_name,
        created_at: candidate.created_at,
        user_id: candidate.user_id,
        reply_to: candidate.reply_to,
        quoted_tweet,
        media,
        request_headers: Vec::new(),
    })
}

fn runtime_cookies_store() -> &'static Mutex<Option<String>> {
    RUNTIME_COOKIES.get_or_init(|| Mutex::new(None))
}

pub(crate) fn install_diagnostic_log(log: LogFile) {
    let store = DIAGNOSTIC_LOG.get_or_init(|| Mutex::new(None));
    if let Ok(mut guard) = store.lock() {
        *guard = Some(log);
    }
}

pub(crate) fn diagnostic_log(level: LogLevel, message: &str) {
    if let Some(store) = DIAGNOSTIC_LOG.get()
        && let Ok(guard) = store.lock()
        && let Some(log) = guard.as_ref()
    {
        let _ = log.append(level, message);
    }
}

pub(crate) fn cookie_line_count(cookies_txt: Option<&str>) -> usize {
    cookies_txt
        .map(|raw| {
            raw.lines()
                .filter(|line| {
                    let trimmed = line.trim();
                    !trimmed.is_empty() && !trimmed.starts_with('#')
                })
                .count()
        })
        .unwrap_or(0)
}

/// Store or clear the in-memory live Netscape `cookies.txt` payload sent by the extension.
pub(crate) fn set_runtime_cookies(cookies_txt: Option<String>) {
    let normalized = cookies_txt.filter(|raw| !raw.trim().is_empty());
    let has_cookies = normalized.is_some();
    let lines = cookie_line_count(normalized.as_deref());
    if let Ok(mut guard) = runtime_cookies_store().lock() {
        *guard = normalized;
    }
    diagnostic_log(
        LogLevel::Info,
        &format!(
            "runtime_cookies: updated in-memory session cookies (has_cookies={has_cookies}, cookie_count={lines})"
        ),
    );
}

pub(crate) fn runtime_cookies_snapshot() -> Option<String> {
    runtime_cookies_store()
        .lock()
        .ok()
        .and_then(|guard| guard.clone())
}

/// Inspect the current in-memory Netscape `cookies.txt` snapshot without ever
/// logging or returning cookie values. Returns `(cookie_count, has_auth_token)`.
pub(crate) fn runtime_cookies_auth_summary() -> (usize, bool) {
    let snapshot = runtime_cookies_snapshot();
    cookies_txt_auth_summary(snapshot.as_deref())
}

pub(crate) fn cookies_txt_auth_summary(cookies_txt: Option<&str>) -> (usize, bool) {
    let Some(raw) = cookies_txt else {
        return (0, false);
    };
    let mut count = 0usize;
    let mut has_auth_token = false;
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        count += 1;
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() >= 7 {
            let domain = cols[0].trim().to_ascii_lowercase();
            let name = cols[5].trim();
            let value = cols[6].trim();
            if (domain.ends_with("x.com") || domain.ends_with("twitter.com"))
                && name == "auth_token"
                && !value.is_empty()
            {
                has_auth_token = true;
            }
        }
    }
    (count, has_auth_token)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CookieSource {
    RuntimeEphemeral,
    ConfiguredFile,
}

impl CookieSource {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::RuntimeEphemeral => "runtime_ephemeral",
            Self::ConfiguredFile => "configured_file",
        }
    }
}

/// Guard for a `cookies.txt` path passed to the sidecar.
///
/// Ephemeral files materialized from `RUNTIME_COOKIES` are removed on drop;
/// user-configured Option A files are left untouched.
pub(crate) struct EphemeralCookiesFile {
    ephemeral: Option<PathBuf>,
    configured: Option<PathBuf>,
    source: CookieSource,
}

impl EphemeralCookiesFile {
    pub(crate) fn path_string(&self) -> Option<String> {
        self.ephemeral
            .as_ref()
            .or(self.configured.as_ref())
            .map(|path| path.display().to_string())
    }

    pub(crate) fn source(&self) -> CookieSource {
        self.source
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
        source: CookieSource::RuntimeEphemeral,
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
        .and_then(|raw| serde_json::from_str::<String>(&raw).ok().or(Some(raw)))
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

pub(crate) fn write_saved_cookies_file_path(
    database: &Database,
    path: Option<&Path>,
    now: &str,
) -> Result<Option<String>, String> {
    match path {
        Some(path) => {
            let display = path.display().to_string();
            let encoded = serde_json::to_string(&display).map_err(|error| error.to_string())?;
            database
                .set_setting(COOKIES_FILE_PATH_SETTING, &encoded, now)
                .map_err(|error| format!("保存 cookies.txt 路径失败：{error}"))?;
            Ok(Some(display))
        }
        None => {
            database
                .delete_setting(COOKIES_FILE_PATH_SETTING)
                .map_err(|error| format!("清除 cookies.txt 路径失败：{error}"))?;
            Ok(None)
        }
    }
}

/// Resolve the active `cookies.txt` file for a sidecar invocation.
///
/// Priority:
/// 1. Option B: live session cookies in process memory -> ephemeral temp file (deleted on Drop).
/// 2. Option A: persisted `download.cookies_file_path` setting if it points to an existing regular file.
pub(crate) fn resolve_cookies_file(database: Option<&Database>) -> Option<EphemeralCookiesFile> {
    if let Some(cookies_txt) = runtime_cookies_snapshot() {
        match write_ephemeral_cookies_file(&cookies_txt) {
            Ok(guard) => return Some(guard),
            Err(error) => {
                diagnostic_log(
                    LogLevel::Warning,
                    &format!("runtime_cookies: failed to materialize ephemeral file ({error})"),
                );
            }
        }
    }
    if let Some(database) = database
        && let Some(saved) = read_saved_cookies_file_path(database)
    {
        let path = Path::new(&saved);
        if path.is_file() {
            return Some(EphemeralCookiesFile {
                ephemeral: None,
                configured: Some(path.to_path_buf()),
                source: CookieSource::ConfiguredFile,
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
            assert_eq!(guard.source(), CookieSource::RuntimeEphemeral);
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
        assert_eq!(guard.source(), CookieSource::RuntimeEphemeral);
        let temp_path = PathBuf::from(guard.path_string().expect("temp path"));
        assert!(temp_path.is_file());
        drop(guard);
        assert!(!temp_path.exists());

        set_runtime_cookies(None);
        assert!(resolve_cookies_file(Some(&database)).is_none());
    }

    #[test]
    fn saved_cookies_file_path_round_trips_valid_json_and_clears_cleanly() {
        let database = Database::open_in_memory().expect("db");
        let temp_file =
            std::env::temp_dir().join(format!("xarchive-option-a-test-{}.txt", std::process::id()));
        std::fs::write(&temp_file, "# Netscape HTTP Cookie File\n").expect("write temp file");

        let validated = validate_cookies_file_path(&temp_file.display().to_string())
            .expect("validate")
            .expect("some path");
        let saved =
            write_saved_cookies_file_path(&database, Some(&validated), "2026-12-06T00:00:00Z")
                .expect("save valid json setting");
        assert_eq!(saved.as_deref(), Some(temp_file.to_string_lossy().as_ref()));
        assert_eq!(
            read_saved_cookies_file_path(&database).as_deref(),
            Some(temp_file.to_string_lossy().as_ref())
        );

        let cleared = write_saved_cookies_file_path(&database, None, "2026-12-06T00:00:01Z")
            .expect("clear setting");
        assert!(cleared.is_none());
        assert!(read_saved_cookies_file_path(&database).is_none());

        let _ = std::fs::remove_file(&temp_file);
    }
}
