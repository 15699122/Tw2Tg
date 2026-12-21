use std::sync::Mutex;

use serde::Deserialize;
use tauri::State;
use xarchive_storage::Database;

use crate::RuntimeState;
use crate::commands::open_batch_database;

#[derive(Debug, Deserialize)]
pub(crate) struct OutputSettingsInput {
    pub settings: xarchive_storage::BatchOutputSettings,
}

const OUTPUT_SETTINGS_KEY: &str = "download.output_settings";

pub(crate) fn read_output_settings(
    database: &Database,
) -> Result<xarchive_storage::BatchOutputSettings, String> {
    match database
        .get_setting(OUTPUT_SETTINGS_KEY)
        .map_err(|error| error.to_string())?
    {
        Some(value) => serde_json::from_str(&value)
            .map_err(|error| format!("invalid persisted output settings: {error}")),
        None => Ok(xarchive_storage::BatchOutputSettings::default()),
    }
}

pub(crate) fn validate_output_settings(
    settings: &xarchive_storage::BatchOutputSettings,
) -> Result<(), String> {
    const MAX_TEMPLATE_BYTES: usize = 512;
    if settings.filename_template.len() > MAX_TEMPLATE_BYTES
        || settings.filename_template.chars().any(char::is_control)
    {
        return Err("filename template is too long or contains control characters".into());
    }
    if matches!(
        settings.naming_mode,
        xarchive_storage::BatchNamingMode::Template
    ) && settings.filename_template.trim().is_empty()
    {
        return Err("filename template is required in template mode".into());
    }
    Ok(())
}

#[tauri::command]
pub(crate) fn get_output_settings(
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<xarchive_storage::BatchOutputSettings, String> {
    let state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    let database = open_batch_database(&state)?;
    read_output_settings(&database)
}

#[tauri::command]
pub(crate) fn get_metadata_output_settings(
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<crate::executor::MetadataOutputSettings, String> {
    let state = state.lock().map_err(|_| "runtime state lock poisoned")?;
    let database = open_batch_database(&state)?;
    Ok(crate::executor::MetadataOutputSettings::read(&database)?.unwrap_or_default())
}

#[tauri::command]
pub(crate) fn save_metadata_output_settings(
    state: State<'_, Mutex<RuntimeState>>,
    settings: crate::executor::MetadataOutputSettings,
) -> Result<crate::executor::MetadataOutputSettings, String> {
    validate_output_settings(&settings.legacy_naming())?;
    let state = state.lock().map_err(|_| "runtime state lock poisoned")?;
    let database = open_batch_database(&state)?;
    database
        .set_setting(
            "download.metadata_output.v4",
            &serde_json::to_string(&settings).map_err(|e| e.to_string())?,
            &crate::clock::now_iso(),
        )
        .map_err(|e| e.to_string())?;
    Ok(settings)
}

/// F3 accepted-set import under the workspace maintenance barrier.
///
/// Linux-only: the turnstile/active lock stops new production sessions while
/// existing ones drain, so the single-transaction import cannot race a writer.
/// Any commit error or conflicting duplicate rolls back the entire accepted set.
#[tauri::command]
pub(crate) fn save_output_settings(
    state: State<'_, Mutex<RuntimeState>>,
    settings: OutputSettingsInput,
) -> Result<xarchive_storage::BatchOutputSettings, String> {
    validate_output_settings(&settings.settings)?;
    let state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    let database = open_batch_database(&state)?;
    let value = serde_json::to_string(&settings.settings).map_err(|error| error.to_string())?;
    database
        .set_setting(OUTPUT_SETTINGS_KEY, &value, &crate::clock::now_iso())
        .map_err(|error| error.to_string())?;
    Ok(settings.settings)
}
