use std::sync::Mutex;

use tauri::State;
use xarchive_storage::Database;

use crate::RuntimeState;
use crate::commands::app::{AppStatus, app_status};
use crate::commands::open_batch_database;

use super::executor_config_for;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct DownloaderSettingsForTransport {
    #[serde(default = "empty_argument_array")]
    pub(crate) gallery_dl_json: String,
    #[serde(default = "empty_argument_array")]
    pub(crate) aria2_json: String,
}

impl Default for DownloaderSettingsForTransport {
    fn default() -> Self {
        Self {
            gallery_dl_json: empty_argument_array(),
            aria2_json: empty_argument_array(),
        }
    }
}

pub(crate) type DownloaderSettings = DownloaderSettingsForTransport;

pub(crate) fn read_downloader_settings(database: &Database) -> Result<DownloaderSettings, String> {
    let raw = database
        .get_setting("download.downloader_arguments")
        .map_err(|error| error.to_string())?;
    let settings = match raw {
        Some(raw) => serde_json::from_str::<DownloaderSettings>(&raw)
            .map_err(|error| format!("invalid persisted downloader settings: {error}"))?,
        None => DownloaderSettings::default(),
    };
    validate_downloader_settings(&settings)?;
    Ok(settings)
}

pub(crate) fn validate_downloader_settings(settings: &DownloaderSettings) -> Result<(), String> {
    for (engine, raw) in [
        ("gallery-dl", &settings.gallery_dl_json),
        ("aria2", &settings.aria2_json),
    ] {
        let args: Vec<String> = serde_json::from_str(raw)
            .map_err(|_| format!("{engine} arguments must be a JSON string array"))?;
        let validation = if engine == "gallery-dl" {
            xarchive_download::downloader_args::validate_gallery_dl_args(&args)
        } else {
            xarchive_download::downloader_args::validate_aria2_args(&args)
        };
        validation.map_err(|error| format!("{engine} arguments rejected: {error}"))?;
    }
    Ok(())
}

pub(crate) fn snapshot_downloader_settings(
    settings: &DownloaderSettings,
    use_aria2: bool,
    tool_compatibility: crate::executor::ToolCompatibility,
) -> Result<crate::executor::DownloaderArgumentSnapshot, String> {
    validate_downloader_settings(settings)?;
    let gallery_dl = serde_json::from_str::<Vec<String>>(&settings.gallery_dl_json)
        .map_err(|_| "gallery-dl arguments must be a JSON string array".to_owned())?;
    let aria2 = serde_json::from_str::<Vec<String>>(&settings.aria2_json)
        .map_err(|_| "aria2 arguments must be a JSON string array".to_owned())?;
    let mut snapshot = crate::executor::DownloaderArgumentSnapshot {
        gallery_dl,
        aria2,
        policy_version: xarchive_download::downloader_args::ARGUMENT_POLICY_VERSION,
        tool_compatibility,
    };
    // Only the selected backend can receive task arguments. Tool identity is
    // bound at execution time to the resolved executable, not a package pin.
    if use_aria2 {
        snapshot.gallery_dl.clear();
    } else {
        snapshot.aria2.clear();
    }
    Ok(snapshot)
}

pub(crate) fn validate_transport_downloader_settings(
    settings: DownloaderSettingsForTransport,
    use_aria2: bool,
    compatibility: crate::executor::ToolCompatibility,
) -> Result<crate::executor::DownloaderArgumentSnapshot, String> {
    snapshot_downloader_settings(&settings, use_aria2, compatibility)
}

pub(crate) fn empty_argument_array() -> String {
    "[]".to_owned()
}

#[tauri::command]
pub(crate) fn get_downloader_argument_settings(
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<serde_json::Value, String> {
    let state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    let settings = read_downloader_settings(&open_batch_database(&state)?)?;
    serde_json::from_str(&serde_json::to_string(&settings).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub(crate) fn save_downloader_argument_settings(
    state: State<'_, Mutex<RuntimeState>>,
    settings: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let settings: DownloaderSettings = serde_json::from_value(settings)
        .map_err(|error| format!("invalid downloader settings: {error}"))?;
    validate_downloader_settings(&settings)?;
    let state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    let database = open_batch_database(&state)?;
    let value = serde_json::to_string(&settings).map_err(|error| error.to_string())?;
    database
        .set_setting(
            "download.downloader_arguments",
            &value,
            &crate::clock::now_iso(),
        )
        .map_err(|error| error.to_string())?;
    serde_json::to_value(settings).map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) fn get_auto_retry_config(
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<crate::config::AutoRetryConfig, String> {
    let state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    Ok(state.config.auto_retry.clone())
}

#[tauri::command]
pub(crate) fn save_auto_retry_config(
    state: State<'_, Mutex<RuntimeState>>,
    config: crate::config::AutoRetryConfig,
) -> Result<crate::config::AutoRetryConfig, String> {
    config.validate()?;
    let mut state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    let paths = crate::portable::PortablePaths::from_root(state.portable_root.clone());
    let mut candidate = state.config.clone();
    candidate.auto_retry = config.clone();
    candidate.save(&paths)?;
    state.config.auto_retry = config.clone();
    Ok(config)
}

#[tauri::command]
pub(crate) fn get_queue_pause_state() -> crate::executor::QueuePauseState {
    crate::executor::current_queue_pause_state()
}

#[tauri::command]
pub(crate) fn resume_download_queue() -> crate::executor::QueuePauseState {
    crate::executor::resume_download_queue()
}

/// Transaction core for a transfer-backend change.
///
/// `candidate` is the configuration the caller wants to accept and `previous` is
/// the configuration that is still in effect and still durable. The runtime is
/// rebuilt onto the candidate **first**: that is the step that can fail after
/// stopping the previous executor, and the only step whose failure must not
/// leave a persisted or reported new value. A failed durable write after a
/// successful rebuild rolls the executor back onto `previous` for the same
/// reason. `state.config` changes only after both halves succeeded.
pub(super) fn apply_transfer_choice(
    state: &mut RuntimeState,
    mut candidate: crate::config::AppConfig,
    previous: &crate::config::AppConfig,
    paths: &crate::portable::PortablePaths,
) -> Result<(), String> {
    let restore = |state: &mut RuntimeState, error: String| match state
        .replace_executor(executor_config_for(state, previous))
    {
        Ok(()) => error,
        Err(restore) => {
            format!("{error}; restoring the previous transfer configuration failed: {restore}")
        }
    };
    if let Err(error) = state.replace_executor(executor_config_for(state, &candidate)) {
        return Err(restore(state, error));
    }
    if let Err(error) = candidate.save(paths) {
        return Err(restore(state, error));
    }
    state.config = candidate;
    Ok(())
}

/// Persist the optional aria2 transfer choice and push it into the executor.
///
/// The executor holds a copy of the configuration, so toggling only takes
/// effect once the executor is rebuilt. gallery-dl performs the byte download
/// whenever the flag is off, so this never depends on aria2 running.
///
/// Failure contract: a toggle is one acceptance decision. When the executor
/// replacement fails, the configuration file and `get_app_status` keep the
/// previous value (see [`apply_transfer_choice`]).
#[tauri::command]
pub(crate) fn set_use_aria2(
    state: State<'_, Mutex<RuntimeState>>,
    use_aria2: bool,
) -> Result<AppStatus, String> {
    if !use_aria2 {
        return Err(
            "aria2-only media transfer is enforced; gallery-dl direct download has been retired"
                .to_owned(),
        );
    }
    let mut state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    let changed = !state.config.download.use_aria2;
    let mut candidate = state.config.clone();
    candidate.download.use_aria2 = true;
    let paths = crate::portable::PortablePaths::from_root(state.portable_root.clone());
    if !changed {
        candidate.save(&paths)?;
        state.config = candidate;
        return Ok(app_status(&state));
    }
    let previous = state.config.clone();
    apply_transfer_choice(&mut state, candidate, &previous, &paths)?;
    state.debug("download", "use_aria2=true transfer backend updated");
    Ok(app_status(&state))
}

#[tauri::command]
pub(crate) fn get_sidecar_path(state: State<'_, Mutex<RuntimeState>>) -> Result<String, String> {
    let state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    let paths = crate::portable::PortablePaths::from_root(state.portable_root.clone());
    Ok(
        crate::portable::resolve_config_path(&paths.root, &state.config.sidecar.gallery_dl)
            .display()
            .to_string(),
    )
}

#[tauri::command]
pub(crate) fn save_aria2_path(
    state: State<'_, Mutex<RuntimeState>>,
    path: String,
) -> Result<crate::aria2::Aria2Installation, String> {
    let validated = crate::aria2::validate_aria2_path(path.clone());
    if !validated.found {
        return Err(validated
            .error
            .unwrap_or_else(|| "the given path is not a working aria2c executable".to_owned()));
    }
    let mut state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    state.config.sidecar.aria2 = validated.path.clone().unwrap_or(path);
    let paths = crate::portable::PortablePaths::from_root(state.portable_root.clone());
    state.config.save(&paths)?;
    Ok(validated)
}
