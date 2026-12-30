//! Tauri commands for scheduled incremental polling (Watch mode).

use std::sync::Mutex;
use std::time::Duration;

use tauri::State;
use xarchive_storage::{
    Database, UpsertWatchTarget, WATCH_BACKFILL_ACTIVE, WATCH_SOURCE_BOOKMARKS,
    normalize_watch_source,
};

use crate::RuntimeState;
use crate::clock::now_iso;
use crate::commands::open_batch_database;
use crate::config::WatchConfig;
use crate::watch::policy::PAUSED_REASON_AUTH_REQUIRED;
use crate::watch::{
    RefreshWatchCookiesResult, TriggerWatchNowResult, UpsertWatchTargetRequest, WatchRunDto,
    WatchRuntimeStatus, WatchScheduler, WatchTargetDto,
};
use crate::websocket_transport::LiveCookieRefreshOutcome;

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
pub(crate) fn set_watch_backfill_mode(
    state: State<'_, Mutex<RuntimeState>>,
    scheduler: State<'_, WatchScheduler>,
    target_id: String,
    mode: String,
    trigger_now: Option<bool>,
) -> Result<WatchTargetDto, String> {
    let updated = {
        let mut state = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        let database = open_batch_database(&state)?;
        let updated = database
            .set_watch_target_backfill_mode(&target_id, &mode, &now_iso())
            .map_err(|error| error.to_string())?
            .ok_or_else(|| format!("未找到监控目标：{target_id}"))?;
        crate::commands::migration::maybe_auto_save_migration_snapshot(&mut state, false);
        updated
    };

    scheduler.wake_loop();
    scheduler.emit_status();

    if trigger_now.unwrap_or(false) && mode == WATCH_BACKFILL_ACTIVE {
        let _ = scheduler.trigger_target_now(&target_id);
        let state = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        let database = open_batch_database(&state)?;
        if let Ok(Some(refreshed)) = database.get_watch_target(&target_id) {
            return Ok(WatchTargetDto::from(refreshed));
        }
    }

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

pub(crate) fn apply_cookie_refresh_and_resume(
    outcome: LiveCookieRefreshOutcome,
    database: &Database,
    scheduler: &WatchScheduler,
    target_id: Option<&str>,
    trigger_now: bool,
    now: &str,
) -> Result<RefreshWatchCookiesResult, String> {
    match outcome {
        LiveCookieRefreshOutcome::ExtensionOffline => Ok(RefreshWatchCookiesResult {
            status: "extension_offline".to_owned(),
            cookie_count: 0,
            has_auth_token: false,
            resumed_target_ids: Vec::new(),
            triggered: false,
            message: "浏览器扩展未连接。请先打开浏览器并确认 XArchive 扩展已连接，或前往「设置」手动配置 cookies.txt。".to_owned(),
        }),
        LiveCookieRefreshOutcome::TimedOut => Ok(RefreshWatchCookiesResult {
            status: "timed_out".to_owned(),
            cookie_count: 0,
            has_auth_token: false,
            resumed_target_ids: Vec::new(),
            triggered: false,
            message: "等待浏览器扩展同步 Cookie 超时。请检查扩展状态后重试，或在「设置」中配置 cookies.txt。".to_owned(),
        }),
        LiveCookieRefreshOutcome::EmptyOrLoggedOut => Ok(RefreshWatchCookiesResult {
            status: "empty_or_logged_out".to_owned(),
            cookie_count: 0,
            has_auth_token: false,
            resumed_target_ids: Vec::new(),
            triggered: false,
            message: "已连接浏览器扩展，但未检测到有效的 X 登录态（缺少 auth_token）。请先在浏览器中登录 x.com 后重试。".to_owned(),
        }),
        LiveCookieRefreshOutcome::Refreshed {
            cookie_count,
            has_auth_token,
        } => {
            let candidates = if let Some(id) = target_id.map(str::trim).filter(|s| !s.is_empty()) {
                match database.get_watch_target(id).map_err(|e| e.to_string())? {
                    Some(target) => vec![target],
                    None => return Err(format!("未找到监控目标：{id}")),
                }
            } else {
                database
                    .list_watch_targets()
                    .map_err(|e| e.to_string())?
                    .into_iter()
                    .filter(|t| t.paused_reason.as_deref() == Some(PAUSED_REASON_AUTH_REQUIRED))
                    .collect()
            };

            let mut resumed_target_ids = Vec::new();
            for target in &candidates {
                let next_run_at = scheduler.initial_next_run_at(target.interval_minutes);
                if database
                    .toggle_watch_target(&target.id, true, Some(&next_run_at), now)
                    .map_err(|e| e.to_string())?
                    .is_some()
                {
                    resumed_target_ids.push(target.id.clone());
                }
            }

            if !resumed_target_ids.is_empty() {
                scheduler.wake_loop();
                scheduler.emit_status();
            }

            let mut triggered = false;
            if trigger_now
                && let Some(single_id) = target_id.map(str::trim).filter(|s| !s.is_empty())
                && let Ok(trigger_res) = scheduler.trigger_target_now(single_id)
            {
                triggered = trigger_res.accepted;
            }

            let message = if resumed_target_ids.is_empty() {
                format!("已从浏览器扩展刷新 {cookie_count} 条登录态 Cookie，当前没有待恢复的鉴权熔断目标。")
            } else if triggered {
                format!(
                    "已从浏览器扩展刷新 {cookie_count} 条登录态 Cookie，恢复 {} 个监控目标并已立即触发复检。",
                    resumed_target_ids.len()
                )
            } else {
                format!(
                    "已从浏览器扩展刷新 {cookie_count} 条登录态 Cookie，并恢复 {} 个鉴权熔断目标。",
                    resumed_target_ids.len()
                )
            };

            Ok(RefreshWatchCookiesResult {
                status: "refreshed".to_owned(),
                cookie_count,
                has_auth_token,
                resumed_target_ids,
                triggered,
                message,
            })
        }
    }
}

#[tauri::command]
pub(crate) fn refresh_watch_cookies_and_resume(
    state: State<'_, Mutex<RuntimeState>>,
    scheduler: State<'_, WatchScheduler>,
    target_id: Option<String>,
    trigger_now: Option<bool>,
) -> Result<RefreshWatchCookiesResult, String> {
    let ws_session = {
        let state = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        state
            .websocket_server
            .as_ref()
            .map(|server| server.session.clone())
    };
    let outcome = match ws_session {
        Some(session) => session.request_live_cookies_detailed(Duration::from_secs(3)),
        None => LiveCookieRefreshOutcome::ExtensionOffline,
    };

    let result = {
        let mut state = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        let database = open_batch_database(&state)?;
        let res = apply_cookie_refresh_and_resume(
            outcome,
            &database,
            &scheduler,
            target_id.as_deref(),
            trigger_now.unwrap_or(false),
            &now_iso(),
        )?;
        if !res.resumed_target_ids.is_empty() {
            crate::commands::migration::maybe_auto_save_migration_snapshot(&mut state, false);
        }
        res
    };

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::SystemClock;
    use crate::watch::runner::{WatchRunOutcome, WatchRunner};
    use crate::watch::scheduler::{JitterSource, QueuePauseProbe, WatchEventSink};
    use std::sync::Arc;

    struct NoopRunner;
    impl WatchRunner for NoopRunner {
        fn execute_target(
            &self,
            _db: &Database,
            _target: &xarchive_storage::WatchTargetRecord,
            _cfg: &WatchConfig,
            _cancel: &crate::executor::CancellationToken,
        ) -> WatchRunOutcome {
            WatchRunOutcome::Succeeded {
                batch_id: None,
                discovered_count: 0,
                new_enqueued_count: 0,
                created_count: 0,
                reused_count: 0,
                skipped_count: 0,
                filtered_limit_count: 0,
                stop_reason: None,
                discovery_stats: None,
                latest_tweet_id: None,
            }
        }
    }

    struct NoopSink;
    impl WatchEventSink for NoopSink {
        fn emit_status_changed(&self, _status: &WatchRuntimeStatus) {}
        fn emit_run_completed(&self, _event: &crate::watch::WatchRunEvent) {}
    }

    struct UnpausedProbe;
    impl QueuePauseProbe for UnpausedProbe {
        fn current(&self) -> crate::executor::QueuePauseState {
            crate::executor::QueuePauseState::default()
        }
    }

    struct ZeroJitter;
    impl JitterSource for ZeroJitter {
        fn sample_unit_signed(&self) -> f64 {
            0.0
        }
    }

    fn seed_auth_paused_db(label: &str) -> (std::path::PathBuf, Database, WatchScheduler) {
        let dir = std::env::temp_dir().join(format!(
            "xarchive-watch-cookie-resume-{label}-{}-{}",
            std::process::id(),
            crate::runtime::timestamp_marker()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let db_path = dir.join("archive.sqlite3");
        let db = Database::open(&db_path).unwrap();
        let target = db
            .upsert_watch_target(
                &UpsertWatchTarget {
                    username: "alice".to_owned(),
                    profile_url: "https://x.com/alice".to_owned(),
                    enabled: true,
                    interval_minutes: 60,
                    ..UpsertWatchTarget::default()
                },
                "2026-12-26T00:00:00Z",
            )
            .unwrap();
        db.apply_watch_target_run_update(
            &target.id,
            &xarchive_storage::WatchTargetRunUpdate::Failed {
                consecutive_failures: 1,
                paused_reason: Some(PAUSED_REASON_AUTH_REQUIRED.to_owned()),
                disable_target: true,
                next_run_at: None,
                error_code: Some("AUTH_REQUIRED".to_owned()),
                error_message: Some("HTTP 401".to_owned()),
                batch_id: None,
                stop_reason: Some("AUTH_REQUIRED".to_owned()),
                updated_at: "2026-12-26T01:00:00Z".to_owned(),
            },
        )
        .unwrap();
        let scheduler = WatchScheduler::new_with_deps(
            WatchConfig::default(),
            db_path.clone(),
            Arc::new(NoopRunner),
            Arc::new(NoopSink),
            Arc::new(UnpausedProbe),
            Arc::new(SystemClock),
            Arc::new(ZeroJitter),
            Duration::from_millis(50),
        );
        (db_path, db, scheduler)
    }

    #[test]
    fn offline_and_logged_out_refresh_never_unpauses_auth_paused_targets() {
        let (db_path, db, scheduler) = seed_auth_paused_db("offline");
        for outcome in [
            LiveCookieRefreshOutcome::ExtensionOffline,
            LiveCookieRefreshOutcome::TimedOut,
            LiveCookieRefreshOutcome::EmptyOrLoggedOut,
        ] {
            let res = apply_cookie_refresh_and_resume(
                outcome,
                &db,
                &scheduler,
                None,
                false,
                "2026-12-26T02:00:00Z",
            )
            .unwrap();
            assert!(res.resumed_target_ids.is_empty());
            assert!(!res.has_auth_token);
            let target = db.get_watch_target("watch-alice").unwrap().unwrap();
            assert!(!target.enabled);
            assert_eq!(
                target.paused_reason.as_deref(),
                Some(PAUSED_REASON_AUTH_REQUIRED)
            );
        }
        let _ = std::fs::remove_dir_all(db_path.parent().unwrap());
    }

    #[test]
    fn valid_cookie_refresh_resumes_auth_paused_target_and_clears_failure_state() {
        let (db_path, db, scheduler) = seed_auth_paused_db("refreshed");
        let res = apply_cookie_refresh_and_resume(
            LiveCookieRefreshOutcome::Refreshed {
                cookie_count: 14,
                has_auth_token: true,
            },
            &db,
            &scheduler,
            None,
            false,
            "2026-12-26T02:00:00Z",
        )
        .unwrap();
        assert_eq!(res.status, "refreshed");
        assert_eq!(res.cookie_count, 14);
        assert!(res.has_auth_token);
        assert_eq!(res.resumed_target_ids, vec!["watch-alice".to_owned()]);
        let target = db.get_watch_target("watch-alice").unwrap().unwrap();
        assert!(target.enabled);
        assert_eq!(target.paused_reason, None);
        assert_eq!(target.consecutive_failures, 0);
        let _ = std::fs::remove_dir_all(db_path.parent().unwrap());
    }
}
