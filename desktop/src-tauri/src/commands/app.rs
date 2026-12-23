//! App status commands: the runtime projection shown on startup and in Settings,
//! component bootstrap status and the runtime health probe.
//!
//! `AppStatus` and `CreateAccountBatchRequest` stay public in this module because
//! the settings, archive and batch domains also use them. Command names, argument
//! shapes, serialized fields and error strings are the registered IPC contract and
//! must not change here.

use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::State;

use crate::RuntimeState;
use crate::batch::BatchFilters;
use crate::commands::refresh_sidecar_state;
use crate::components::ComponentBootstrapStatus;

#[derive(Debug, Serialize, ts_rs::TS)]
pub struct AppStatus {
    pub app_name: &'static str,
    pub app_version: &'static str,
    pub sidecar: String,
    pub database: String,
    pub platform: &'static str,
    pub archive_root: String,
    pub gallery_dl_path: Option<String>,
    pub database_error: Option<String>,
    pub sidecar_error: Option<String>,
    pub executor: String,
    pub download_setup_required: bool,
    pub logs_root: String,
    pub logging_level: String,
    #[ts(type = "number")]
    pub max_log_files: usize,
    /// Whether the optional aria2 transfer backend is enabled. When false,
    /// gallery-dl downloads the media bytes itself and aria2 never starts.
    pub use_aria2: bool,
    pub update_channel: crate::updater::UpdateChannel,
}

#[derive(Debug, Serialize, ts_rs::TS)]
pub struct PortableSetup {
    pub portable_root: String,
    pub download_root: String,
    pub system_download_root: Option<String>,
    pub required: bool,
}

#[derive(Debug, Serialize, ts_rs::TS)]
pub struct GalleryDlInstallation {
    pub found: bool,
    pub version: Option<String>,
    pub path: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct CreateAccountBatchRequest {
    #[serde(default)]
    pub metadata_output: Option<crate::executor::MetadataOutputSettings>,
    pub username: String,
    pub profile_url: String,
    pub browser: Option<String>,
    pub profile: Option<String>,
    #[serde(default)]
    pub filters: BatchFilters,
    #[serde(default)]
    pub output_settings: Option<xarchive_storage::BatchOutputSettings>,
}

fn sidecar_status(state: &RuntimeState) -> String {
    if state.sidecar.is_some() {
        "ready".to_owned()
    } else if state.sidecar_error.is_some() {
        "failed".to_owned()
    } else {
        "not_configured".to_owned()
    }
}

pub(crate) fn app_status(state: &RuntimeState) -> AppStatus {
    AppStatus {
        app_name: "XArchive",
        app_version: env!("CARGO_PKG_VERSION"),
        sidecar: sidecar_status(state),
        database: if state.database_ready {
            "ready".to_owned()
        } else {
            "error".to_owned()
        },
        platform: std::env::consts::OS,
        archive_root: state.download_root.display().to_string(),
        gallery_dl_path: Some(
            crate::portable::resolve_config_path(
                &state.portable_root,
                &state.config.sidecar.gallery_dl,
            )
            .display()
            .to_string(),
        ),
        database_error: state.database_error.clone(),
        sidecar_error: state.sidecar_error.clone(),
        executor: if state.executor.is_running() {
            "ready".to_owned()
        } else {
            "stopped".to_owned()
        },
        download_setup_required: state.download_setup_required,
        logs_root: state.logs_root.display().to_string(),
        logging_level: state.config.logging.effective_level().as_str().to_owned(),
        max_log_files: state.config.logging.max_files,
        use_aria2: true,
        update_channel: state.config.update.effective_channel(),
    }
}

#[tauri::command]
pub(crate) fn get_component_bootstrap_status(
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<ComponentBootstrapStatus, String> {
    let state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    crate::components::ComponentManager::from_root(state.portable_root.join("components"))
        .map(|manager| manager.bootstrap_status())
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) fn get_app_status(state: State<'_, Mutex<RuntimeState>>) -> AppStatus {
    let mut state = state.lock().expect("runtime state lock poisoned");
    refresh_sidecar_state(&mut state);
    app_status(&state)
}

#[tauri::command]
pub(crate) fn get_runtime_health(state: State<'_, Mutex<RuntimeState>>) -> bool {
    state
        .lock()
        .expect("runtime state lock poisoned")
        .database_ready
}

#[tauri::command]
pub(crate) fn save_update_channel(
    state: State<'_, Mutex<RuntimeState>>,
    channel: crate::updater::UpdateChannel,
) -> Result<AppStatus, String> {
    let mut state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    state.config.update.channel = Some(channel);
    let paths = crate::portable::PortablePaths::from_root(state.portable_root.clone());
    state.config.save(&paths)?;
    crate::commands::migration::maybe_auto_save_migration_snapshot(&mut state, false);
    Ok(app_status(&state))
}

#[tauri::command]
pub(crate) async fn check_for_updates(
    state: State<'_, Mutex<RuntimeState>>,
    channel: Option<crate::updater::UpdateChannel>,
) -> Result<crate::updater::UpdateCheckResult, String> {
    let (network, effective_channel) = {
        let state = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        (
            state.config.network.clone(),
            channel.unwrap_or_else(|| state.config.update.effective_channel()),
        )
    };
    let current_version = env!("CARGO_PKG_VERSION").to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        crate::updater::check_latest_release(&current_version, effective_channel, &network)
    })
    .await
    .map_err(|error| format!("update check task failed: {error}"))?
}

#[tauri::command]
pub(crate) async fn download_verified_update(
    state: State<'_, Mutex<RuntimeState>>,
    download_url: String,
    asset_name: String,
    asset_size: u64,
    sha256_hex: String,
) -> Result<crate::updater::DownloadedUpdateResult, String> {
    let (updates_dir, network) = {
        let state = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        (
            state.cache_root.join("updates"),
            state.config.network.clone(),
        )
    };
    tauri::async_runtime::spawn_blocking(move || {
        crate::updater::download_and_verify_update(
            &updates_dir,
            &download_url,
            &asset_name,
            asset_size,
            &sha256_hex,
            &network,
        )
    })
    .await
    .map_err(|error| format!("update download task failed: {error}"))?
}

#[tauri::command]
pub(crate) fn open_update_folder(state: State<'_, Mutex<RuntimeState>>) -> Result<(), String> {
    let updates_dir = {
        let state = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        state.cache_root.join("updates")
    };
    std::fs::create_dir_all(&updates_dir).map_err(|error| error.to_string())?;
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut cmd = std::process::Command::new("explorer");
        cmd.arg(&updates_dir);
        cmd
    };
    #[cfg(target_os = "linux")]
    let mut command = {
        let mut cmd = std::process::Command::new("xdg-open");
        cmd.arg(&updates_dir);
        cmd
    };
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    let mut command = {
        let mut cmd = std::process::Command::new("open");
        cmd.arg(&updates_dir);
        cmd
    };
    command
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("failed to open updates folder: {error}"))
}
