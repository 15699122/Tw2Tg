//! Background directory watcher for Telegram Desktop `result.json` exports.
//!
//! Scans the configured watch directory plus up to 2 nested subdirectory levels
//! (supporting Telegram Desktop's default `ChatExport_YYYY-MM-DD/result.json`
//! layout), applies a two-pass size/mtime stability debounce + JSON readability
//! check, deduplicates already-processed files, and isolates errors without
//! terminating the watcher thread.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use xarchive_core::{ReconcileOptions, ReconcileReport, ReconcileScope};
use xarchive_storage::{Database, DesktopResultJsonProvider, reconcile_channel};

use crate::RuntimeState;
use crate::clock::now_iso;
use crate::commands::settings::ensure_windows_notification_aumid;

pub const WATCH_MODE_PREVIEW_NOTIFY: &str = "preview_notify";
pub const WATCH_MODE_AUTO_RECONCILE: &str = "auto_reconcile";
pub const RECONCILE_EXPORT_DETECTED_EVENT: &str = "reconcile:export-detected";

const POLL_INTERVAL: Duration = Duration::from_secs(2);
const MAX_SUBDIR_DEPTH: usize = 2;
const MAX_SEEN_SIGNATURES: usize = 256;

fn default_watch_mode() -> String {
    WATCH_MODE_PREVIEW_NOTIFY.to_owned()
}

fn default_include_local_disk_check() -> bool {
    true
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq, ts_rs::TS)]
pub struct ReconcileWatchConfig {
    #[serde(default)]
    pub watch_enabled: bool,
    #[serde(default)]
    pub watch_dir: Option<String>,
    #[serde(default = "default_watch_mode")]
    pub watch_mode: String,
    #[serde(default = "default_include_local_disk_check")]
    pub watch_include_local_disk_check: bool,
}

impl Default for ReconcileWatchConfig {
    fn default() -> Self {
        Self {
            watch_enabled: false,
            watch_dir: None,
            watch_mode: default_watch_mode(),
            watch_include_local_disk_check: default_include_local_disk_check(),
        }
    }
}

impl ReconcileWatchConfig {
    pub fn validate(&mut self) -> Result<(), String> {
        let mode = self.watch_mode.trim().to_ascii_lowercase();
        if mode.is_empty() {
            self.watch_mode = default_watch_mode();
        } else if matches!(
            mode.as_str(),
            WATCH_MODE_PREVIEW_NOTIFY | WATCH_MODE_AUTO_RECONCILE
        ) {
            self.watch_mode = mode;
        } else {
            return Err(format!(
                "unsupported reconcile_watch.watch_mode '{}': expected '{}' or '{}'",
                self.watch_mode, WATCH_MODE_PREVIEW_NOTIFY, WATCH_MODE_AUTO_RECONCILE
            ));
        }
        self.watch_dir = self
            .watch_dir
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        if self.watch_enabled && self.watch_dir.is_none() {
            return Err("启用目录自动监听前请先选择导出目录。".to_owned());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, ts_rs::TS)]
pub struct ReconcileExportDetectedEvent {
    pub result_json_path: String,
    pub detected_at: String,
    pub mode: String,
    pub preview_report: Option<ReconcileReport>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Serialize, ts_rs::TS)]
pub struct ReconcileWatchStatus {
    pub state: String,
    pub watch_dir: Option<String>,
    pub watch_mode: String,
    pub watch_enabled: bool,
    pub watch_include_local_disk_check: bool,
    pub last_detected_path: Option<String>,
    pub last_detected_at: Option<String>,
    pub last_error: Option<String>,
    pub latest_event: Option<ReconcileExportDetectedEvent>,
}

impl ReconcileWatchStatus {
    pub fn from_config(config: &ReconcileWatchConfig) -> Self {
        Self {
            state: if config.watch_enabled {
                "watching".to_owned()
            } else {
                "disabled".to_owned()
            },
            watch_dir: config.watch_dir.clone(),
            watch_mode: config.watch_mode.clone(),
            watch_enabled: config.watch_enabled,
            watch_include_local_disk_check: config.watch_include_local_disk_check,
            last_detected_path: None,
            last_detected_at: None,
            last_error: None,
            latest_event: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct FileSignature {
    pub canonical_path: String,
    pub file_size: u64,
    pub mtime_unix: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum StabilityOutcome {
    PendingDebounce,
    NotReady(String),
    Stable(FileSignature),
}

/// Discover `result.json` files (case-insensitive) in `root` and up to 2 nested
/// subdirectory levels (e.g., `<watch_dir>/ChatExport_2026-12-18/result.json`),
/// sorted newest-mtime first.
pub(crate) fn discover_result_json_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    if !root.exists() {
        return Err(format!("监听目录不存在：{}", root.display()));
    }
    if !root.is_dir() {
        return Err(format!("监听路径不是有效文件夹：{}", root.display()));
    }
    let mut found: Vec<(u64, PathBuf)> = Vec::new();
    collect_result_json_recursive(root, 0, &mut found)?;
    found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    Ok(found.into_iter().map(|(_, path)| path).collect())
}

fn collect_result_json_recursive(
    dir: &Path,
    depth: usize,
    out: &mut Vec<(u64, PathBuf)>,
) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|error| {
        format!(
            "无法读取监听目录 {}（无权限或路径不可访问）：{error}",
            dir.display()
        )
    })?;
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_file() {
            if path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|name| name.eq_ignore_ascii_case("result.json"))
            {
                let mtime = file_mtime_unix(&path).unwrap_or(0);
                out.push((mtime, path));
            }
        } else if file_type.is_dir() && depth < MAX_SUBDIR_DEPTH {
            let _ = collect_result_json_recursive(&path, depth + 1, out);
        }
    }
    Ok(())
}

fn file_mtime_unix(path: &Path) -> Option<u64> {
    fs::metadata(path)
        .ok()?
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|d| d.as_secs())
}

pub(crate) fn read_file_signature(path: &Path) -> Result<FileSignature, String> {
    let meta = fs::metadata(path).map_err(|e| format!("无法读取文件元数据：{e}"))?;
    if !meta.is_file() {
        return Err("目标路径不是普通文件".to_owned());
    }
    let file_size = meta.len();
    if file_size == 0 {
        return Err("result.json 为空文件，可能仍在写入中".to_owned());
    }
    let mtime_unix = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let canonical = fs::canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .to_string_lossy()
        .into_owned();
    Ok(FileSignature {
        canonical_path: canonical,
        file_size,
        mtime_unix,
    })
}

fn is_valid_json_file(path: &Path) -> Result<(), String> {
    let file = fs::File::open(path).map_err(|e| format!("无法打开 result.json：{e}"))?;
    let reader = std::io::BufReader::new(file);
    let _: serde_json::Value = serde_json::from_reader(reader)
        .map_err(|e| format!("result.json 尚未写完或格式无效：{e}"))?;
    Ok(())
}

/// Two-pass stability check: first observation records `(size, mtime)` and
/// returns `PendingDebounce`; a subsequent observation with the exact same
/// `(size, mtime)` validates JSON readability and returns `Stable`.
pub(crate) fn check_file_stability(
    path: &Path,
    pending: &mut HashMap<String, (u64, u64)>,
    require_two_passes: bool,
) -> StabilityOutcome {
    let sig = match read_file_signature(path) {
        Ok(sig) => sig,
        Err(reason) => return StabilityOutcome::NotReady(reason),
    };
    let current = (sig.file_size, sig.mtime_unix);
    if require_two_passes {
        match pending.get(&sig.canonical_path).copied() {
            Some(prev) if prev == current => {}
            _ => {
                pending.insert(sig.canonical_path.clone(), current);
                return StabilityOutcome::PendingDebounce;
            }
        }
    }
    if let Err(reason) = is_valid_json_file(path) {
        pending.insert(sig.canonical_path.clone(), current);
        return StabilityOutcome::NotReady(reason);
    }
    pending.remove(&sig.canonical_path);
    StabilityOutcome::Stable(sig)
}

#[derive(Default)]
pub(crate) struct WatcherTracker {
    pub pending: HashMap<String, (u64, u64)>,
    pub seen: HashSet<FileSignature>,
}

impl WatcherTracker {
    pub fn mark_seen(&mut self, sig: FileSignature) {
        if self.seen.len() >= MAX_SEEN_SIGNATURES {
            self.seen.clear();
        }
        self.seen.insert(sig);
    }
}

/// Execute one watch-directory poll cycle against `database`, returning any
/// newly processed event (or `None` when nothing new stabilized).
pub(crate) fn poll_watch_dir_once(
    database: &Database,
    archive_root: &Path,
    expected_chat_id: &str,
    config: &ReconcileWatchConfig,
    tracker: &mut WatcherTracker,
    require_two_passes: bool,
    now: &str,
) -> Result<Option<ReconcileExportDetectedEvent>, String> {
    let Some(dir_str) = config.watch_dir.as_deref() else {
        return Err("未配置导出监听目录".to_owned());
    };
    let files = discover_result_json_files(Path::new(dir_str))?;
    let Some(latest) = files.first() else {
        return Ok(None);
    };

    let sig = match check_file_stability(latest, &mut tracker.pending, require_two_passes) {
        StabilityOutcome::PendingDebounce => return Ok(None),
        StabilityOutcome::NotReady(_) => return Ok(None),
        StabilityOutcome::Stable(sig) => sig,
    };

    if tracker.seen.contains(&sig) {
        return Ok(None);
    }

    let trimmed_chat = expected_chat_id.trim();
    if trimmed_chat.is_empty() {
        tracker.mark_seen(sig);
        return Ok(Some(ReconcileExportDetectedEvent {
            result_json_path: latest.display().to_string(),
            detected_at: now.to_owned(),
            mode: config.watch_mode.clone(),
            preview_report: None,
            error: Some("尚未配置目标 Telegram Chat ID，无法自动对账。".to_owned()),
        }));
    }

    let dry_run = config.watch_mode != WATCH_MODE_AUTO_RECONCILE;
    let provider = DesktopResultJsonProvider::from_path(
        latest.clone(),
        Some(trimmed_chat.to_owned()),
        ReconcileScope::Full,
    );
    let options = ReconcileOptions {
        expected_chat_id: trimmed_chat.to_owned(),
        scope: ReconcileScope::Full,
        include_local_disk_check: config.watch_include_local_disk_check,
        archive_root: Some(archive_root.to_path_buf()),
        dry_run,
        allow_chat_id_mismatch: false,
    };

    let outcome = reconcile_channel(database, &provider, &options, now);
    tracker.mark_seen(sig);

    match outcome {
        Ok(report) => Ok(Some(ReconcileExportDetectedEvent {
            result_json_path: latest.display().to_string(),
            detected_at: now.to_owned(),
            mode: config.watch_mode.clone(),
            preview_report: Some(report),
            error: None,
        })),
        Err(error) => Ok(Some(ReconcileExportDetectedEvent {
            result_json_path: latest.display().to_string(),
            detected_at: now.to_owned(),
            mode: config.watch_mode.clone(),
            preview_report: None,
            error: Some(error.to_string()),
        })),
    }
}

struct WatcherShared {
    config: ReconcileWatchConfig,
    status: ReconcileWatchStatus,
    tracker: WatcherTracker,
}

pub struct ReconcileWatcher {
    shared: Arc<Mutex<WatcherShared>>,
    stopping: Arc<AtomicBool>,
    wake: Mutex<Option<mpsc::SyncSender<()>>>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl ReconcileWatcher {
    pub fn new(config: ReconcileWatchConfig) -> Self {
        let status = ReconcileWatchStatus::from_config(&config);
        Self {
            shared: Arc::new(Mutex::new(WatcherShared {
                config,
                status,
                tracker: WatcherTracker::default(),
            })),
            stopping: Arc::new(AtomicBool::new(false)),
            wake: Mutex::new(None),
            thread: Mutex::new(None),
        }
    }

    pub fn status(&self) -> ReconcileWatchStatus {
        self.shared
            .lock()
            .map(|guard| guard.status.clone())
            .unwrap_or_else(|_| ReconcileWatchStatus::from_config(&ReconcileWatchConfig::default()))
    }

    pub fn start_if_enabled(&self, app: AppHandle) {
        let enabled = self
            .shared
            .lock()
            .map(|guard| guard.config.watch_enabled)
            .unwrap_or(false);
        if enabled {
            self.ensure_thread_running(app);
        }
    }

    pub fn update_config(
        &self,
        app: AppHandle,
        config: ReconcileWatchConfig,
    ) -> ReconcileWatchStatus {
        let enabled = config.watch_enabled;
        let next_status = {
            let mut guard = self.shared.lock().expect("watcher lock");
            let dir_changed = guard.config.watch_dir != config.watch_dir;
            guard.config = config.clone();
            if dir_changed {
                guard.tracker.pending.clear();
                guard.tracker.seen.clear();
            }
            guard.status.watch_enabled = config.watch_enabled;
            guard.status.watch_dir = config.watch_dir.clone();
            guard.status.watch_mode = config.watch_mode.clone();
            guard.status.watch_include_local_disk_check = config.watch_include_local_disk_check;
            guard.status.last_error = None;
            guard.status.state = if enabled {
                if let Some(dir) = config.watch_dir.as_deref() {
                    if let Err(err) = discover_result_json_files(Path::new(dir)) {
                        guard.status.last_error = Some(err);
                        "error".to_owned()
                    } else {
                        "watching".to_owned()
                    }
                } else {
                    "error".to_owned()
                }
            } else {
                "disabled".to_owned()
            };
            guard.status.clone()
        };

        if enabled {
            self.ensure_thread_running(app);
            if let Ok(guard) = self.wake.lock()
                && let Some(tx) = guard.as_ref()
            {
                let _ = tx.try_send(());
            }
        } else {
            self.stop_thread();
        }
        next_status
    }

    pub fn scan_now(
        &self,
        app: &AppHandle,
    ) -> Result<Option<ReconcileExportDetectedEvent>, String> {
        let (config, db_path, archive_root, chat_id, toast_enabled) = {
            let state_mutex = app.state::<Mutex<RuntimeState>>();
            let state = state_mutex
                .lock()
                .map_err(|_| "runtime unavailable".to_owned())?;
            let config = self
                .shared
                .lock()
                .map_err(|_| "watcher unavailable".to_owned())?
                .config
                .clone();
            (
                config,
                state.executor.database_path().to_path_buf(),
                state.download_root.clone(),
                state.config.telegram.chat_id.clone(),
                state.config.notification.desktop_toast_enabled,
            )
        };
        let database = Database::open(&db_path).map_err(|e| e.to_string())?;
        let now = now_iso();
        let outcome = {
            let mut guard = self
                .shared
                .lock()
                .map_err(|_| "watcher unavailable".to_owned())?;
            // Explicit manual scan clears seen cache for the latest file so the user
            // always gets fresh feedback on demand.
            guard.tracker.seen.clear();
            poll_watch_dir_once(
                &database,
                &archive_root,
                &chat_id,
                &config,
                &mut guard.tracker,
                false,
                &now,
            )
        };
        match outcome {
            Ok(Some(event)) => {
                self.record_and_notify(app, &event, toast_enabled);
                Ok(Some(event))
            }
            Ok(None) => Ok(None),
            Err(err) => {
                if let Ok(mut guard) = self.shared.lock() {
                    guard.status.last_error = Some(err.clone());
                    if guard.config.watch_enabled {
                        guard.status.state = "error".to_owned();
                    }
                }
                Err(err)
            }
        }
    }

    pub fn stop_thread(&self) {
        self.stopping.store(true, Ordering::Release);
        if let Ok(mut wake) = self.wake.lock()
            && let Some(tx) = wake.take()
        {
            let _ = tx.try_send(());
        }
        if let Ok(mut handle) = self.thread.lock()
            && let Some(join) = handle.take()
        {
            let _ = join.join();
        }
    }

    fn ensure_thread_running(&self, app: AppHandle) {
        if let Ok(guard) = self.thread.lock()
            && guard.as_ref().is_some_and(|h| !h.is_finished())
        {
            return;
        }
        self.stopping.store(false, Ordering::Release);
        let (tx, rx) = mpsc::sync_channel::<()>(1);
        if let Ok(mut wake) = self.wake.lock() {
            *wake = Some(tx);
        }
        let shared = Arc::clone(&self.shared);
        let stopping = Arc::clone(&self.stopping);
        let join = thread::Builder::new()
            .name("reconcile-watcher".into())
            .spawn(move || {
                while !stopping.load(Ordering::Acquire) {
                    let _ = rx.recv_timeout(POLL_INTERVAL);
                    if stopping.load(Ordering::Acquire) {
                        break;
                    }
                    run_background_tick(&app, &shared);
                }
            });
        if let Ok(handle) = join
            && let Ok(mut slot) = self.thread.lock()
        {
            *slot = Some(handle);
        }
    }

    fn record_and_notify(
        &self,
        app: &AppHandle,
        event: &ReconcileExportDetectedEvent,
        toast_enabled: bool,
    ) {
        record_event_into_shared(&self.shared, event);
        emit_and_notify(app, event, toast_enabled);
    }
}

fn run_background_tick(app: &AppHandle, shared: &Arc<Mutex<WatcherShared>>) {
    let config = {
        let Ok(guard) = shared.lock() else {
            return;
        };
        if !guard.config.watch_enabled {
            return;
        }
        guard.config.clone()
    };

    let Some(state_mutex) = app.try_state::<Mutex<RuntimeState>>() else {
        return;
    };
    let (db_path, archive_root, chat_id, toast_enabled) = {
        let Ok(state) = state_mutex.lock() else {
            return;
        };
        (
            state.executor.database_path().to_path_buf(),
            state.download_root.clone(),
            state.config.telegram.chat_id.clone(),
            state.config.notification.desktop_toast_enabled,
        )
    };
    let Ok(database) = Database::open(&db_path) else {
        return;
    };
    let now = now_iso();
    let result = {
        let Ok(mut guard) = shared.lock() else {
            return;
        };
        poll_watch_dir_once(
            &database,
            &archive_root,
            &chat_id,
            &config,
            &mut guard.tracker,
            true,
            &now,
        )
    };
    match result {
        Ok(Some(event)) => {
            record_event_into_shared(shared, &event);
            emit_and_notify(app, &event, toast_enabled);
        }
        Ok(None) => {
            if let Ok(mut guard) = shared.lock()
                && guard.config.watch_enabled
                && guard.status.state == "error"
            {
                guard.status.state = "watching".to_owned();
                guard.status.last_error = None;
            }
        }
        Err(error) => {
            if let Ok(mut guard) = shared.lock() {
                guard.status.state = "error".to_owned();
                guard.status.last_error = Some(error);
            }
        }
    }
}

fn record_event_into_shared(
    shared: &Arc<Mutex<WatcherShared>>,
    event: &ReconcileExportDetectedEvent,
) {
    if let Ok(mut guard) = shared.lock() {
        guard.status.last_detected_path = Some(event.result_json_path.clone());
        guard.status.last_detected_at = Some(event.detected_at.clone());
        guard.status.last_error = event.error.clone();
        guard.status.latest_event = Some(event.clone());
        if guard.config.watch_enabled {
            guard.status.state = if event.error.is_some() {
                "error".to_owned()
            } else {
                "watching".to_owned()
            };
        }
    }
}

fn emit_and_notify(app: &AppHandle, event: &ReconcileExportDetectedEvent, toast_enabled: bool) {
    let _ = app.emit(RECONCILE_EXPORT_DETECTED_EVENT, event);
    if !toast_enabled {
        return;
    }
    let body = if let Some(report) = &event.preview_report {
        let total = report.missing_count
            + report.partial_count
            + report.duplicate_count
            + report.orphan_count
            + report.missing_local_count;
        if total == 0 {
            "检测到新的 Telegram 导出，频道与本地归档完全一致。".to_owned()
        } else {
            format!("检测到新的 Telegram 导出，发现 {total} 项待核对差异。")
        }
    } else if let Some(err) = &event.error {
        format!("检测到新的 Telegram 导出，但预检失败：{err}")
    } else {
        return;
    };
    use tauri_plugin_notification::NotificationExt;
    let _ = ensure_windows_notification_aumid(&app.config().identifier, "XArchive", None);
    let _ = app
        .notification()
        .builder()
        .title("XArchive 对账体检")
        .body(body)
        .show();
}

#[cfg(test)]
#[path = "reconcile_watcher_tests.rs"]
mod tests;
