//! Tauri commands for scheduled incremental polling (Watch mode).

use std::sync::Mutex;

use tauri::State;
use xarchive_storage::{UpsertWatchTarget, WATCH_SOURCE_BOOKMARKS, normalize_watch_source};

use crate::RuntimeState;
use crate::clock::now_iso;
use crate::commands::open_batch_database;
use crate::config::WatchConfig;
use crate::watch::{
    TriggerWatchNowResult, UpsertWatchTargetRequest, WatchRunDto, WatchRuntimeStatus,
    WatchScheduler, WatchTargetDto,
};

#[tauri::command]
pub(crate) fn list_watch_targets(
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<Vec<WatchTargetDto>, String> {
    let state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    let database = open_batch_database(&state)?;
    database
        .list_watch_targets()
        .map(|items| items.into_iter().map(WatchTargetDto::from).collect())
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) fn upsert_watch_target(
    state: State<'_, Mutex<RuntimeState>>,
    scheduler: State<'_, WatchScheduler>,
    request: UpsertWatchTargetRequest,
) -> Result<WatchTargetDto, String> {
    let raw_profile = request
        .profile_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| {
            if request
                .source_type
                .as_deref()
                .is_some_and(|s| s.eq_ignore_ascii_case(WATCH_SOURCE_BOOKMARKS))
            {
                xarchive_storage::WATCH_BOOKMARKS_URL.to_owned()
            } else {
                format!(
                    "https://x.com/{}",
                    request.username.trim().trim_start_matches('@')
                )
            }
        });
    let (source_type, source_key, username, profile_url, _default_id) = normalize_watch_source(
        request.source_type.as_deref(),
        request.source_key.as_deref(),
        &request.username,
        &raw_profile,
    )
    .map_err(|e| e.to_string())?;
    let default_interval = scheduler.config().default_interval_minutes;
    let interval_minutes = request.interval_minutes.unwrap_or(default_interval);
    let next_run_at = if request.enabled {
        Some(scheduler.initial_next_run_at(interval_minutes))
    } else {
        None
    };

    let saved = {
        let mut state = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        let database = open_batch_database(&state)?;
        let saved = database
            .upsert_watch_target(
                &UpsertWatchTarget {
                    id: request.id,
                    source_type: Some(source_type),
                    source_key: Some(source_key),
                    username,
                    profile_url,
                    enabled: request.enabled,
                    interval_minutes,
                    include_reposts: request.include_reposts,
                    include_without_media: request.include_without_media,
                    media_kind: request.media_kind,
                    tags: request.tags,
                    browser: request.browser,
                    profile: request.profile,
                    next_run_at,
                },
                &now_iso(),
            )
            .map_err(|error| error.to_string())?;
        crate::commands::migration::maybe_auto_save_migration_snapshot(&mut state, false);
        saved
    };

    scheduler.wake_loop();
    scheduler.emit_status();
    Ok(WatchTargetDto::from(saved))
}

#[tauri::command]
pub(crate) fn delete_watch_target(
    state: State<'_, Mutex<RuntimeState>>,
    scheduler: State<'_, WatchScheduler>,
    target_id: String,
) -> Result<bool, String> {
    let deleted = {
        let mut state = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        let database = open_batch_database(&state)?;
        let deleted = database
            .delete_watch_target(&target_id)
            .map_err(|error| error.to_string())?;
        if deleted {
            crate::commands::migration::maybe_auto_save_migration_snapshot(&mut state, false);
        }
        deleted
    };
    scheduler.emit_status();
    Ok(deleted)
}

#[tauri::command]
pub(crate) fn toggle_watch_target(
    state: State<'_, Mutex<RuntimeState>>,
    scheduler: State<'_, WatchScheduler>,
    target_id: String,
    enabled: bool,
) -> Result<WatchTargetDto, String> {
    let next_run_at = if enabled {
        let interval = {
            let state = state
                .lock()
                .map_err(|_| "runtime state lock poisoned".to_owned())?;
            let database = open_batch_database(&state)?;
            database
                .get_watch_target(&target_id)
                .map_err(|error| error.to_string())?
                .map(|t| t.interval_minutes)
                .unwrap_or_else(|| scheduler.config().default_interval_minutes)
        };
        Some(scheduler.initial_next_run_at(interval))
    } else {
        None
    };

    let updated = {
        let mut state = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        let database = open_batch_database(&state)?;
        let updated = database
            .toggle_watch_target(&target_id, enabled, next_run_at.as_deref(), &now_iso())
            .map_err(|error| error.to_string())?
            .ok_or_else(|| format!("未找到监控目标：{target_id}"))?;
        crate::commands::migration::maybe_auto_save_migration_snapshot(&mut state, false);
        updated
    };

    if enabled {
        scheduler.wake_loop();
    }
    scheduler.emit_status();
    Ok(WatchTargetDto::from(updated))
}

#[tauri::command]
pub(crate) fn trigger_watch_target_now(
    scheduler: State<'_, WatchScheduler>,
    target_id: String,
) -> Result<TriggerWatchNowResult, String> {
    scheduler.trigger_target_now(&target_id)
}

#[tauri::command]
pub(crate) fn list_watch_runs(
    state: State<'_, Mutex<RuntimeState>>,
    target_id: Option<String>,
    limit: Option<u32>,
) -> Result<Vec<WatchRunDto>, String> {
    let state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    let database = open_batch_database(&state)?;
    database
        .list_watch_runs(target_id.as_deref(), limit.unwrap_or(20))
        .map(|items| items.into_iter().map(WatchRunDto::from).collect())
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) fn get_watch_runtime_status(scheduler: State<'_, WatchScheduler>) -> WatchRuntimeStatus {
    scheduler.status()
}

#[tauri::command]
pub(crate) fn update_watch_settings(
    state: State<'_, Mutex<RuntimeState>>,
    scheduler: State<'_, WatchScheduler>,
    config: WatchConfig,
) -> Result<WatchRuntimeStatus, String> {
    config.validate()?;
    {
        let mut state = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        let paths = crate::portable::PortablePaths::from_root(state.portable_root.clone());
        let mut candidate = state.config.clone();
        candidate.watch = config.clone();
        candidate.save(&paths)?;
        state.config.watch = config.clone();
        crate::commands::migration::maybe_auto_save_migration_snapshot(&mut state, false);
    }
    Ok(scheduler.update_config(config))
}
