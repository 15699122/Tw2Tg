use std::sync::Mutex;

use serde::Deserialize;
use tauri::{Manager, State};

use crate::RuntimeState;
use crate::commands::app::{AppStatus, app_status};
use crate::commands::open_batch_database;
use crate::config::{LogLevel, MAX_LOG_MAX_FILES, MIN_LOG_MAX_FILES};

#[derive(Debug, Clone, Deserialize)]
pub struct ApplicationSettingsInput {
    pub logging_level: LogLevel,
    pub max_log_files: usize,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ThemePreference {
    System,
    Light,
    Dark,
}

const THEME_SETTINGS_KEY: &str = "ui.theme";

impl ThemePreference {
    pub(super) fn parse(value: &str) -> Result<Self, String> {
        serde_json::from_str(value)
            .map_err(|error| format!("invalid persisted theme preference: {error}"))
    }
}

pub(crate) fn tauri_theme_for_preference(theme: ThemePreference) -> Option<tauri::Theme> {
    match theme {
        ThemePreference::Light => Some(tauri::Theme::Light),
        ThemePreference::Dark => Some(tauri::Theme::Dark),
        ThemePreference::System => None,
    }
}

pub(crate) fn apply_window_theme(app: &tauri::AppHandle, theme: ThemePreference) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_theme(tauri_theme_for_preference(theme));
    }
}

#[tauri::command]
pub(crate) fn get_theme_preference(
    app: tauri::AppHandle,
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<ThemePreference, String> {
    let preference = {
        let state = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        let database = open_batch_database(&state)?;
        match database
            .get_setting(THEME_SETTINGS_KEY)
            .map_err(|error| error.to_string())?
        {
            Some(value) => ThemePreference::parse(&value)?,
            None => ThemePreference::System,
        }
    };
    apply_window_theme(&app, preference);
    Ok(preference)
}

#[tauri::command]
pub(crate) fn save_theme_preference(
    app: tauri::AppHandle,
    state: State<'_, Mutex<RuntimeState>>,
    theme: ThemePreference,
) -> Result<ThemePreference, String> {
    {
        let state = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        let database = open_batch_database(&state)?;
        let value = serde_json::to_string(&theme).map_err(|error| error.to_string())?;
        database
            .set_setting(THEME_SETTINGS_KEY, &value, &crate::clock::now_iso())
            .map_err(|error| error.to_string())?;
    }
    apply_window_theme(&app, theme);
    Ok(theme)
}

#[tauri::command]
pub(crate) fn save_application_settings(
    state: State<'_, Mutex<RuntimeState>>,
    settings: ApplicationSettingsInput,
) -> Result<AppStatus, String> {
    if !(MIN_LOG_MAX_FILES..=MAX_LOG_MAX_FILES).contains(&settings.max_log_files) {
        return Err(format!(
            "max_log_files must be between {MIN_LOG_MAX_FILES} and {MAX_LOG_MAX_FILES}"
        ));
    }
    let mut state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    // The user picked a level, so it is stored as an explicit choice and keeps
    // winning over the build channel default on every later start.
    state.config.logging.level = Some(settings.logging_level);
    state.config.logging.max_files = settings.max_log_files;
    let paths = crate::portable::PortablePaths::from_root(state.portable_root.clone());
    state.debug(
        "logging",
        &format!(
            "user selected level={} (channel={} default={}) max_files={}",
            settings.logging_level.as_str(),
            crate::build_channel::release_channel().as_str(),
            crate::build_channel::channel_default_log_level().as_str(),
            settings.max_log_files,
        ),
    );
    state.config.save(&paths)?;
    state.log_file = crate::logging::LogFile::open(
        &state.logs_root,
        settings.logging_level,
        settings.max_log_files,
    )
    .map(|log| log.with_secrets(state.config.log_secrets()))
    .ok();
    crate::commands::migration::maybe_auto_save_migration_snapshot(&mut state, false);
    Ok(app_status(&state))
}
