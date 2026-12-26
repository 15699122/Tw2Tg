//! Archive-root self-contained migration commands and lifecycle hooks.
//!
//! Snapshots are stored at `<archive_root>/.xarchive-migration/xarchive-state.v1.json`.
//! They carry all non-sensitive settings and core business data (tweets, authors,
//! media, tags, auto-tag rules, known accounts, and confirmed Telegram delivery
//! facts) while strictly excluding credentials (Bot Token, Cookies, proxy auth,
//! aria2 RPC secret).

use std::path::Path;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::State;
use xarchive_core::{
    ARCHIVE_MIGRATION_DIR, ARCHIVE_MIGRATION_FILE, MigrationNetworkTimeouts,
    MigrationProxySettings, MigrationSettings, MigrationTelegramSettings, ProxyMode,
    sanitize_proxy_for_migration,
};
use xarchive_storage::{
    Database, MigrationImportReport, MigrationSnapshotSummary, build_migration_snapshot_envelope,
    read_and_verify_migration_snapshot, write_migration_snapshot_atomic,
};

use crate::RuntimeState;
use crate::config::{AppConfig, CredentialRotationResumePolicy, LogLevel};

const AUTO_SAVE_THROTTLE_MS: u128 = 2_000;

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
pub(crate) struct MigrationNotice {
    /// `"auto_imported"` or `"pending_merge"`.
    pub kind: String,
    pub snapshot_id: String,
    pub exported_at: String,
    #[ts(type = "number")]
    pub tweets_imported: usize,
    #[ts(type = "number")]
    pub tags_imported: usize,
    #[ts(type = "number")]
    pub rules_imported: usize,
    #[ts(type = "number")]
    pub telegram_deliveries_imported: usize,
    #[ts(type = "number")]
    pub rebuilt_from_tweets_count: u64,
    #[ts(type = "number")]
    pub snapshot_tweet_count: usize,
    #[ts(type = "number")]
    pub snapshot_tag_count: usize,
    #[ts(type = "number")]
    pub snapshot_rule_count: usize,
    pub telegram_enabled: bool,
    pub summary_text: String,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
pub(crate) struct MigrationInspectionResult {
    /// `"missing"` | `"empty_target"` | `"already_imported"` | `"has_updates"` | `"ignored"` | `"invalid"`.
    pub status: String,
    pub archive_root: String,
    pub snapshot_path: String,
    pub auto_sync_enabled: bool,
    pub has_companion_secrets: bool,
    pub summary: Option<MigrationSnapshotSummary>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
pub(crate) struct MigrationImportOutcome {
    pub report: MigrationImportReport,
    #[ts(type = "number")]
    pub rebuilt_from_tweets_count: u64,
    pub telegram_enabled: bool,
    pub telegram_token_imported: bool,
    pub telegram_token_note: Option<String>,
    pub summary_text: String,
}

fn now_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0)
}

pub(crate) fn build_migration_settings_from_config(config: &AppConfig) -> MigrationSettings {
    MigrationSettings {
        use_aria2: config.download.use_aria2,
        logging_level: config.logging.level.map(|level| level.as_str().to_owned()),
        logging_max_files: config.logging.max_files,
        theme: None,
        proxy: MigrationProxySettings {
            proxy_mode: config.network.proxy_mode.as_str().to_owned(),
            proxy: sanitize_proxy_for_migration(config.network.proxy.as_deref()),
        },
        network_timeouts: MigrationNetworkTimeouts {
            extraction_timeout_seconds: config.network.extraction_timeout_seconds,
            discovery_timeout_seconds: config.network.discovery_timeout_seconds,
            aria2_connect_timeout_seconds: config.network.aria2_connect_timeout_seconds,
            aria2_idle_timeout_seconds: config.network.aria2_idle_timeout_seconds,
            aria2_max_tries: config.network.aria2_max_tries,
            transfer_timeout_seconds: config.network.transfer_timeout_seconds,
            telegram_timeout_seconds: config.network.telegram_timeout_seconds,
        },
        auto_retry: serde_json::to_value(&config.auto_retry).ok(),
        notification: serde_json::to_value(&config.notification).ok(),
        watch: serde_json::to_value(&config.watch).ok(),
        telegram: MigrationTelegramSettings {
            enabled: config.telegram.enabled,
            endpoint_mode: match config.telegram.endpoint_mode {
                xarchive_telegram::EndpointMode::Cloud => "cloud".to_owned(),
                xarchive_telegram::EndpointMode::Local => "local".to_owned(),
            },
            api_base: xarchive_core::redact_query_secrets(&xarchive_core::redact_url_credentials(
                &config.telegram.api_base,
            )),
            chat_id: config.telegram.chat_id.clone(),
            message_thread_id: config.telegram.message_thread_id,
            auto_send_on_archive: config.telegram.auto_send_on_archive,
            delete_local_files_after_confirmed: config.telegram.delete_local_files_after_confirmed,
            credential_rotation_resume_policy: match config
                .telegram
                .credential_rotation_resume_policy
            {
                CredentialRotationResumePolicy::Automatic => "automatic".to_owned(),
                CredentialRotationResumePolicy::Confirm => "confirm".to_owned(),
            },
            upload_mode: match config.telegram.upload_mode {
                xarchive_telegram::UploadMode::Display => "display".to_owned(),
                xarchive_telegram::UploadMode::OriginalFile => "original_file".to_owned(),
            },
            connect_timeout_seconds: config.telegram.connect_timeout_seconds,
            upload_processing_timeout_seconds: config.telegram.upload_processing_timeout_seconds,
        },
        extra_settings: Vec::new(),
    }
}

pub(crate) fn apply_migration_settings_to_config(
    config: &mut AppConfig,
    settings: &MigrationSettings,
) {
    config.download.use_aria2 = settings.use_aria2;
    if let Some(level) = settings.logging_level.as_deref() {
        config.logging.level = match level {
            "debug" => Some(LogLevel::Debug),
            "info" => Some(LogLevel::Info),
            "warn" | "warning" => Some(LogLevel::Warning),
            "error" => Some(LogLevel::Error),
            _ => config.logging.level,
        };
    }
    if settings.logging_max_files > 0 {
        config.logging.max_files = settings.logging_max_files;
    }
    match settings.proxy.proxy_mode.as_str() {
        "direct" => config.network.proxy_mode = ProxyMode::Direct,
        "manual" => config.network.proxy_mode = ProxyMode::Manual,
        "system" => config.network.proxy_mode = ProxyMode::System,
        _ => {}
    }
    config.network.proxy = sanitize_proxy_for_migration(settings.proxy.proxy.as_deref());
    if settings.network_timeouts.extraction_timeout_seconds > 0 {
        config.network.extraction_timeout_seconds =
            settings.network_timeouts.extraction_timeout_seconds;
    }
    if settings.network_timeouts.discovery_timeout_seconds > 0 {
        config.network.discovery_timeout_seconds =
            settings.network_timeouts.discovery_timeout_seconds;
    }
    if settings.network_timeouts.aria2_connect_timeout_seconds > 0 {
        config.network.aria2_connect_timeout_seconds =
            settings.network_timeouts.aria2_connect_timeout_seconds;
    }
    if settings.network_timeouts.aria2_idle_timeout_seconds > 0 {
        config.network.aria2_idle_timeout_seconds =
            settings.network_timeouts.aria2_idle_timeout_seconds;
    }
    if settings.network_timeouts.aria2_max_tries > 0 {
        config.network.aria2_max_tries = settings.network_timeouts.aria2_max_tries;
    }
    if settings.network_timeouts.transfer_timeout_seconds > 0 {
        config.network.transfer_timeout_seconds =
            settings.network_timeouts.transfer_timeout_seconds;
    }
    if settings.network_timeouts.telegram_timeout_seconds > 0 {
        config.network.telegram_timeout_seconds =
            settings.network_timeouts.telegram_timeout_seconds;
    }
    if let Some(value) = &settings.auto_retry
        && let Ok(parsed) = serde_json::from_value(value.clone())
    {
        config.auto_retry = parsed;
    }
    if let Some(value) = &settings.notification
        && let Ok(parsed) = serde_json::from_value(value.clone())
    {
        config.notification = parsed;
    }
    if let Some(value) = &settings.watch
        && let Ok(parsed) = serde_json::from_value::<crate::config::WatchConfig>(value.clone())
        && parsed.validate().is_ok()
    {
        config.watch = parsed;
    }

    // Apply non-sensitive Telegram settings (never touches credentials).
    let tg = &settings.telegram;
    config.telegram.enabled = tg.enabled;
    config.telegram.endpoint_mode = match tg.endpoint_mode.as_str() {
        "local" => xarchive_telegram::EndpointMode::Local,
        _ => xarchive_telegram::EndpointMode::Cloud,
    };
    if !tg.api_base.trim().is_empty() {
        config.telegram.api_base = tg.api_base.clone();
    }
    config.telegram.chat_id = tg.chat_id.clone();
    config.telegram.message_thread_id = tg.message_thread_id;
    config.telegram.auto_send_on_archive = tg.auto_send_on_archive;
    config.telegram.delete_local_files_after_confirmed = tg.delete_local_files_after_confirmed;
    config.telegram.credential_rotation_resume_policy =
        match tg.credential_rotation_resume_policy.as_str() {
            "confirm" => CredentialRotationResumePolicy::Confirm,
            _ => CredentialRotationResumePolicy::Automatic,
        };
    config.telegram.upload_mode = match tg.upload_mode.as_str() {
        "original_file" => xarchive_telegram::UploadMode::OriginalFile,
        _ => xarchive_telegram::UploadMode::Display,
    };
    if tg.connect_timeout_seconds > 0 {
        config.telegram.connect_timeout_seconds = tg.connect_timeout_seconds;
    }
    if tg.upload_processing_timeout_seconds > 0 {
        config.telegram.upload_processing_timeout_seconds = tg.upload_processing_timeout_seconds;
    }
}

fn open_state_database(state: &RuntimeState) -> Result<Database, String> {
    let paths = crate::portable::PortablePaths::from_root(state.portable_root.clone());
    Database::open(state.config.database_path(&paths)).map_err(|error| error.to_string())
}

pub(crate) fn save_snapshot_for_state(
    state: &mut RuntimeState,
) -> Result<MigrationSnapshotSummary, String> {
    if state.download_setup_required {
        return Err("请先完成下载目录设置后再保存迁移快照。".to_owned());
    }
    if !state.download_root.is_dir() {
        std::fs::create_dir_all(&state.download_root)
            .map_err(|error| format!("无法访问下载目录：{error}"))?;
    }
    let database = open_state_database(state)?;
    let settings = build_migration_settings_from_config(&state.config);
    let payload = database
        .export_migration_payload(settings)
        .map_err(|error| format!("导出迁移数据失败：{error}"))?;
    let exported_at = crate::clock::now_iso();
    let envelope =
        build_migration_snapshot_envelope(env!("CARGO_PKG_VERSION"), &exported_at, payload)
            .map_err(|error| format!("构建迁移快照失败：{error}"))?;
    let summary = write_migration_snapshot_atomic(&state.download_root, &envelope)
        .map_err(|error| format!("写入迁移快照失败：{error}"))?;
    state.last_migration_auto_save_ms = now_millis();
    Ok(summary)
}

/// Best-effort throttled auto-save hook. Never blocks or fails caller flows.
pub(crate) fn maybe_auto_save_migration_snapshot(state: &mut RuntimeState, force: bool) {
    if state.download_setup_required || !state.database_ready || !state.download_root.is_dir() {
        return;
    }
    let now = now_millis();
    if !force && now.saturating_sub(state.last_migration_auto_save_ms) < AUTO_SAVE_THROTTLE_MS {
        return;
    }
    let auto_sync = open_state_database(state)
        .ok()
        .and_then(|db| db.migration_auto_sync_enabled().ok())
        .unwrap_or(true);
    if !auto_sync {
        return;
    }
    match save_snapshot_for_state(state) {
        Ok(summary) => {
            state.debug(
                "migration",
                &format!(
                    "auto-saved snapshot {} ({} tweets, {} rules)",
                    summary.snapshot_id, summary.tweet_count, summary.auto_tag_rule_count
                ),
            );
        }
        Err(error) => {
            state.warn("migration", &format!("auto-save skipped/failed: {error}"));
        }
    }
}

fn inspect_at(
    database: &Database,
    archive_root: &Path,
) -> Result<MigrationInspectionResult, String> {
    let snapshot_path = archive_root
        .join(ARCHIVE_MIGRATION_DIR)
        .join(ARCHIVE_MIGRATION_FILE)
        .display()
        .to_string();
    let auto_sync_enabled = database.migration_auto_sync_enabled().unwrap_or(true);
    let has_companion_secrets =
        crate::commands::migration_secrets::has_companion_secrets(archive_root);
    if !archive_root.is_dir() {
        return Ok(MigrationInspectionResult {
            status: "missing".to_owned(),
            archive_root: archive_root.display().to_string(),
            snapshot_path,
            auto_sync_enabled,
            has_companion_secrets: false,
            summary: None,
            error: None,
        });
    }
    match read_and_verify_migration_snapshot(archive_root) {
        Ok(None) => Ok(MigrationInspectionResult {
            status: "missing".to_owned(),
            archive_root: archive_root.display().to_string(),
            snapshot_path,
            auto_sync_enabled,
            has_companion_secrets,
            summary: None,
            error: None,
        }),
        Ok(Some((envelope, size_bytes))) => {
            let summary = MigrationSnapshotSummary {
                path: snapshot_path.clone(),
                schema_version: envelope.schema_version,
                app_version: envelope.app_version.clone(),
                exported_at: envelope.exported_at.clone(),
                snapshot_id: envelope.snapshot_id.clone(),
                content_sha256: envelope.content_sha256.clone(),
                size_bytes,
                tweet_count: envelope.payload.tweets.len(),
                tag_count: envelope.payload.tags.len(),
                auto_tag_rule_count: envelope.payload.auto_tag_rules.len(),
                telegram_delivery_count: envelope.payload.telegram_deliveries.len(),
            };
            let last_imported = database
                .last_imported_migration_snapshot_id()
                .ok()
                .flatten();
            let ignored = database.ignored_migration_snapshot_id().ok().flatten();
            let is_empty = database.is_migration_target_empty().unwrap_or(false);
            let status = if last_imported.as_deref() == Some(envelope.snapshot_id.as_str()) {
                "already_imported"
            } else if ignored.as_deref() == Some(envelope.snapshot_id.as_str()) {
                "ignored"
            } else if is_empty {
                "empty_target"
            } else {
                "has_updates"
            };
            Ok(MigrationInspectionResult {
                status: status.to_owned(),
                archive_root: archive_root.display().to_string(),
                snapshot_path,
                auto_sync_enabled,
                has_companion_secrets,
                summary: Some(summary),
                error: None,
            })
        }
        Err(error) => Ok(MigrationInspectionResult {
            status: "invalid".to_owned(),
            archive_root: archive_root.display().to_string(),
            snapshot_path,
            auto_sync_enabled,
            has_companion_secrets,
            summary: None,
            error: Some(error.to_string()),
        }),
    }
}

fn format_recovery_summary(
    tweets: usize,
    rules: usize,
    rebuilt: u64,
    telegram_enabled: bool,
) -> String {
    let total_tweets = tweets + rebuilt as usize;
    let mut text = format!("已从下载目录恢复 {total_tweets} 条归档、{rules} 条标签规则与全部设置");
    if telegram_enabled {
        text.push_str("；若启用了 Telegram，将自动沿用本机凭据或请检查连接");
    }
    text.push('。');
    text
}

pub(crate) fn import_snapshot_into_state(
    state: &mut RuntimeState,
    archive_root: &Path,
) -> Result<MigrationImportOutcome, String> {
    let Some((envelope, _)) = read_and_verify_migration_snapshot(archive_root)
        .map_err(|error| format!("迁移快照校验失败：{error}"))?
    else {
        return Err("下载目录中未找到有效的迁移快照。".to_owned());
    };
    let database = open_state_database(state)?;
    let now = crate::clock::now_iso();
    let report = database
        .import_migration_snapshot_with_archive_root(&envelope, archive_root, &now)
        .map_err(|error| format!("导入迁移快照失败：{error}"))?;

    if !report.already_imported {
        apply_migration_settings_to_config(&mut state.config, &envelope.payload.settings);
        let paths = crate::portable::PortablePaths::from_root(state.portable_root.clone());
        let _ = state.config.save(&paths);
    }

    // Opportunistically index any newer `tweet.json` files under `Tweets/`.
    let rebuilt_from_tweets_count =
        crate::commands::library::rebuild_library_index_at(&database, archive_root)
            .map(|r| r.imported)
            .unwrap_or(0);

    let telegram_enabled = state.config.telegram.enabled;
    let summary_text = format_recovery_summary(
        report.tweets_imported,
        report.rules_imported,
        rebuilt_from_tweets_count,
        telegram_enabled,
    );
    Ok(MigrationImportOutcome {
        report,
        rebuilt_from_tweets_count,
        telegram_enabled,
        telegram_token_imported: false,
        telegram_token_note: None,
        summary_text,
    })
}

/// Called on startup and whenever the download/archive directory is configured
/// or switched.
///
/// - Empty target DB + valid snapshot -> automatically imports idempotently and
///   populates an `auto_imported` notice for the frontend banner.
/// - Non-empty target DB + newer snapshot -> never overwrites silently; sets a
///   `pending_merge` notice so the user can merge or ignore.
pub(crate) fn detect_and_maybe_auto_import(state: &mut RuntimeState) {
    if state.download_setup_required || !state.database_ready || !state.download_root.is_dir() {
        return;
    }
    let archive_root = state.download_root.clone();
    let Ok(database) = open_state_database(state) else {
        return;
    };
    let Ok(inspection) = inspect_at(&database, &archive_root) else {
        return;
    };
    let Some(summary) = inspection.summary else {
        return;
    };
    match inspection.status.as_str() {
        "empty_target" => match import_snapshot_into_state(state, &archive_root) {
            Ok(outcome) => {
                state.debug(
                    "migration",
                    &format!(
                        "auto-imported snapshot {} ({} tweets, {} rules, {} rebuilt)",
                        outcome.report.snapshot_id,
                        outcome.report.tweets_imported,
                        outcome.report.rules_imported,
                        outcome.rebuilt_from_tweets_count
                    ),
                );
                state.migration_notice = Some(MigrationNotice {
                    kind: "auto_imported".to_owned(),
                    snapshot_id: outcome.report.snapshot_id,
                    exported_at: summary.exported_at,
                    tweets_imported: outcome.report.tweets_imported,
                    tags_imported: outcome.report.tags_imported,
                    rules_imported: outcome.report.rules_imported,
                    telegram_deliveries_imported: outcome.report.telegram_deliveries_imported,
                    rebuilt_from_tweets_count: outcome.rebuilt_from_tweets_count,
                    snapshot_tweet_count: summary.tweet_count,
                    snapshot_tag_count: summary.tag_count,
                    snapshot_rule_count: summary.auto_tag_rule_count,
                    telegram_enabled: outcome.telegram_enabled,
                    summary_text: outcome.summary_text,
                });
            }
            Err(error) => {
                state.warn("migration", &format!("auto-import failed: {error}"));
            }
        },
        "has_updates" => {
            state.migration_notice = Some(MigrationNotice {
                kind: "pending_merge".to_owned(),
                snapshot_id: summary.snapshot_id,
                exported_at: summary.exported_at,
                tweets_imported: 0,
                tags_imported: 0,
                rules_imported: 0,
                telegram_deliveries_imported: 0,
                rebuilt_from_tweets_count: 0,
                snapshot_tweet_count: summary.tweet_count,
                snapshot_tag_count: summary.tag_count,
                snapshot_rule_count: summary.auto_tag_rule_count,
                telegram_enabled: state.config.telegram.enabled,
                summary_text: format!(
                    "检测到下载目录存在较新的迁移快照（{} 条归档、{} 条标签、{} 条规则），可一键合并导入。",
                    summary.tweet_count, summary.tag_count, summary.auto_tag_rule_count
                ),
            });
        }
        _ => {}
    }
}

#[tauri::command]
pub(crate) fn save_archive_migration_snapshot(
    state: State<'_, Mutex<RuntimeState>>,
    include_secrets: Option<bool>,
) -> Result<MigrationSnapshotSummary, String> {
    let mut state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    let summary = save_snapshot_for_state(&mut state)?;
    if include_secrets.unwrap_or(false) {
        let token = crate::commands::migration_secrets::read_active_telegram_bot_token(&state)?;
        let _ = crate::commands::migration_secrets::write_companion_secrets(
            &state.download_root,
            token,
            &crate::clock::now_iso(),
        )?;
    }
    Ok(summary)
}

#[tauri::command]
pub(crate) fn inspect_archive_migration_snapshot(
    state: State<'_, Mutex<RuntimeState>>,
    directory: Option<String>,
) -> Result<MigrationInspectionResult, String> {
    let state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    let target_dir = directory
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| state.download_root.clone());
    let database = open_state_database(&state)?;
    inspect_at(&database, &target_dir)
}

#[tauri::command]
pub(crate) async fn import_archive_migration_snapshot(
    state: State<'_, Mutex<RuntimeState>>,
    scheduler: State<'_, crate::watch::WatchScheduler>,
    directory: Option<String>,
    import_secrets: Option<bool>,
) -> Result<MigrationImportOutcome, String> {
    let (mut outcome, secret_import_plan, has_companion, updated_watch_config) = {
        let mut state = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        let target_dir = directory
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| state.download_root.clone());
        let outcome = import_snapshot_into_state(&mut state, &target_dir)?;
        let updated_watch_config = if !outcome.report.already_imported {
            Some(state.config.watch.clone())
        } else {
            None
        };
        state.migration_notice = None;
        let has_companion = crate::commands::migration_secrets::has_companion_secrets(&target_dir);
        let plan = if import_secrets.unwrap_or(false) {
            match crate::commands::migration_secrets::read_companion_secrets(&target_dir)?
                .and_then(|s| s.telegram_bot_token)
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty())
            {
                Some(raw_token) => {
                    let paths =
                        crate::portable::PortablePaths::from_root(state.portable_root.clone());
                    let db_path = state.config.database_path(&paths);
                    Some((
                        state.telegram_secrets.clone(),
                        db_path,
                        state.config.telegram.clone(),
                        state.telegram_proxy(),
                        raw_token,
                    ))
                }
                None => None,
            }
        } else {
            None
        };
        (outcome, plan, has_companion, updated_watch_config)
    };

    if let Some(watch_config) = updated_watch_config {
        scheduler.update_config(watch_config);
    }

    let wants_secrets = import_secrets.unwrap_or(false);
    if let Some((Some(mut store), db_path, tg_config, proxy_result, raw_token)) = secret_import_plan
    {
        match proxy_result {
            Err(proxy_err) => {
                outcome.telegram_token_note = Some(format!(
                    "快照已导入，但 Telegram 代理配置解析失败，未能校验 Bot Token：{proxy_err}"
                ));
            }
            Ok(proxy) => {
                let res = tauri::async_runtime::spawn_blocking(move || {
                    crate::commands::migration_secrets::activate_imported_telegram_bot_token(
                        &mut store, &db_path, &tg_config, proxy, &raw_token,
                    )
                })
                .await
                .map_err(|e| format!("Bot Token 导入任务异常：{e}"))?;
                match res {
                    Ok(_) => {
                        outcome.telegram_token_imported = true;
                        outcome
                            .summary_text
                            .push_str(" 已同步导入并激活 Telegram Bot Token。");
                        if let Ok(mut guard) = state.lock() {
                            let _ = guard.restart_telegram_sender();
                        }
                    }
                    Err(error) => {
                        outcome.telegram_token_note =
                            Some(format!("快照已导入，但 Bot Token 校验失败：{error}"));
                    }
                }
            }
        }
    } else if secret_import_plan.is_some() {
        outcome.telegram_token_note =
            Some("快照已导入，但当前平台凭据库不可用，未能写入 Bot Token。".to_owned());
    } else if wants_secrets {
        outcome.telegram_token_note = Some(
            "快照已导入，但下载目录中未找到有效的独立凭据文件（xarchive-secrets.local.json），未导入 Telegram Bot Token。"
                .to_owned(),
        );
    } else if has_companion {
        outcome.telegram_token_note = Some(
            "快照已导入；检测到独立凭据文件，如需同步导入 Telegram Bot Token，请开启「包含敏感凭据」开关后再次点击导入。"
                .to_owned(),
        );
    }

    Ok(outcome)
}

#[tauri::command]
pub(crate) fn set_archive_migration_auto_sync(
    state: State<'_, Mutex<RuntimeState>>,
    enabled: bool,
) -> Result<bool, String> {
    let state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    let database = open_state_database(&state)?;
    database
        .set_migration_auto_sync_enabled(enabled, &crate::clock::now_iso())
        .map_err(|error| error.to_string())?;
    Ok(enabled)
}

#[tauri::command]
pub(crate) fn get_archive_migration_notice(
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<Option<MigrationNotice>, String> {
    let state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    Ok(state.migration_notice.clone())
}

#[tauri::command]
pub(crate) fn dismiss_archive_migration_notice(
    state: State<'_, Mutex<RuntimeState>>,
    ignore_snapshot: Option<bool>,
) -> Result<(), String> {
    let mut state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    if ignore_snapshot.unwrap_or(false)
        && let Some(notice) = state.migration_notice.as_ref()
        && let Ok(database) = open_state_database(&state)
    {
        let _ = database
            .set_ignored_migration_snapshot_id(&notice.snapshot_id, &crate::clock::now_iso());
    }
    state.migration_notice = None;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use xarchive_core::{ArchiveAuthor, ArchiveMedia, ArchiveMetadata};

    fn unique_dir(label: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "xarchive-e2e-mig-{label}-{}-{}",
            std::process::id(),
            now_millis()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn old_version_snapshot_auto_restores_into_fresh_new_version_instance() {
        let shared_archive_root = unique_dir("shared-archive");
        let old_portable_root = unique_dir("old-portable");
        let new_portable_root = unique_dir("new-portable");

        // 1. Old version sets up state, archives a tweet, creates tags/rules, confirms Telegram delivery, and saves snapshot.
        let mut old_state = RuntimeState::initialize_at(old_portable_root.clone());
        old_state.download_root = shared_archive_root.clone();
        old_state.download_setup_required = false;
        old_state.config.download.initialized = true;
        old_state.config.download.use_aria2 = false;
        old_state.config.network.proxy_mode = ProxyMode::Manual;
        old_state.config.network.proxy = Some("http://alice:SECRET_PW@127.0.0.1:7890".into());
        old_state.config.telegram.enabled = true;
        old_state.config.telegram.chat_id = "-100999888".into();
        old_state.config.telegram.auto_send_on_archive = true;
        old_state.config.auto_retry.enabled = true;
        old_state.config.auto_retry.max_attempts = 5;
        old_state.config.watch.enabled = true;
        old_state.config.watch.default_interval_minutes = 45;

        {
            let db = open_state_database(&old_state).unwrap();
            let user_id = db
                .upsert_user("77", Some("bob"), Some("Bob"), "2026-12-15T08:00:00Z")
                .unwrap();
            let row = db
                .insert_tweet_for_user(
                    "888001",
                    "https://x.com/bob/status/888001",
                    "post",
                    "archived in old version",
                    Some(user_id),
                    "2026-12-15T08:00:00Z",
                )
                .unwrap();
            let meta = ArchiveMetadata {
                schema_version: 1,
                tweet_id: "888001".into(),
                url: "https://x.com/bob/status/888001".into(),
                tweet_type: "post".into(),
                author: ArchiveAuthor {
                    user_id: Some("77".into()),
                    username: Some("bob".into()),
                    display_name: Some("Bob".into()),
                },
                created_at: Some("2026-12-15T07:00:00Z".into()),
                text: "archived in old version".into(),
                media: vec![ArchiveMedia {
                    index: 1,
                    media_id: Some("m-888".into()),
                    media_type: "photo".into(),
                    file: "media/01.jpg".into(),
                    mime_type: Some("image/jpeg".into()),
                    size_bytes: 5,
                    sha256: "f".repeat(64),
                }],
                archived_at: "2026-12-15T08:00:00Z".into(),
                reply_to: None,
                quoted_tweet: None,
            };
            db.update_tweet_metadata(row, &meta, "Tweets/bob/888001")
                .unwrap();
            db.insert_media(row, &meta.media[0], "2026-12-15T08:00:00Z")
                .unwrap();
            db.add_tweet_tag_by_id("888001", "keep", "2026-12-15T08:00:00Z")
                .unwrap();
            db.add_auto_tag_rule("username", "bob", "bob-art", "2026-12-15T08:00:00Z")
                .unwrap();
            db.upsert_watch_target(
                &xarchive_storage::UpsertWatchTarget {
                    id: None,
                    source_type: None,
                    source_key: None,
                    username: "bob".into(),
                    profile_url: "https://x.com/bob".into(),
                    enabled: true,
                    interval_minutes: 45,
                    include_reposts: false,
                    include_without_media: false,
                    media_kind: Some("media".into()),
                    tags: vec!["bob-watch".into()],
                    browser: None,
                    profile: None,
                    next_run_at: None,
                },
                "2026-12-15T08:00:00Z",
            )
            .unwrap();
            db.execute_batch(&format!(
                "INSERT INTO telegram_outbox (
                    bot_identity, target_scope, chat_id, idempotency_key, request_fingerprint, message_kind,
                    tweet_id, state, attempt_count, request_started, telegram_message_id,
                    created_at, updated_at
                 ) VALUES (
                    'telegram-bot:77', '-100999888:none', '-100999888', 'tweet-888001:media:0', 'fp-888', 'photo',
                    {row}, 'SENT', 1, 1, '555', '2026-12-15T08:05:00Z', '2026-12-15T08:05:00Z'
                 );"
            ))
            .unwrap();
        }

        let summary = save_snapshot_for_state(&mut old_state).expect("save snapshot");
        assert_eq!(summary.tweet_count, 1);
        assert_eq!(summary.auto_tag_rule_count, 1);
        assert_eq!(summary.telegram_delivery_count, 1);

        // Verify proxy password was stripped from snapshot on disk.
        let raw_snap = std::fs::read_to_string(&summary.path).unwrap();
        assert!(!raw_snap.contains("SECRET_PW"));
        assert!(raw_snap.contains("http://127.0.0.1:7890"));

        // 2. Fresh new-version instance points to the same shared_archive_root.
        let mut new_state = RuntimeState::initialize_at(new_portable_root.clone());
        new_state.download_root = shared_archive_root.clone();
        new_state.download_setup_required = false;
        detect_and_maybe_auto_import(&mut new_state);

        // Verify automatic restoration!
        let notice = new_state
            .migration_notice
            .as_ref()
            .expect("auto_imported notice");
        assert_eq!(notice.kind, "auto_imported");
        assert_eq!(notice.tweets_imported, 1);
        assert_eq!(notice.rules_imported, 1);
        assert_eq!(notice.telegram_deliveries_imported, 1);
        assert!(notice.telegram_enabled);

        assert!(!new_state.config.download.use_aria2);
        assert_eq!(new_state.config.network.proxy_mode, ProxyMode::Manual);
        assert_eq!(
            new_state.config.network.proxy.as_deref(),
            Some("http://127.0.0.1:7890")
        );
        assert!(new_state.config.telegram.enabled);
        assert_eq!(new_state.config.telegram.chat_id, "-100999888");
        assert_eq!(new_state.config.auto_retry.max_attempts, 5);
        assert!(new_state.config.watch.enabled);
        assert_eq!(new_state.config.watch.default_interval_minutes, 45);

        let new_db = open_state_database(&new_state).unwrap();
        let restored_watch = new_db.list_watch_targets().unwrap();
        assert_eq!(restored_watch.len(), 1);
        assert_eq!(restored_watch[0].username, "bob");
        assert!(restored_watch[0].next_run_at.is_some());
        let detail = new_db.get_archived_tweet_detail("888001").unwrap().unwrap();
        assert_eq!(detail.card.username.as_deref(), Some("bob"));
        assert!(detail.card.tags.contains(&"keep".to_owned()));
        let new_row = new_db.tweet_row_id("888001").unwrap();
        assert!(
            new_db
                .all_outbox_entries_confirmed_for_tweet("telegram-bot:77", "-100999888", new_row)
                .unwrap()
        );
        assert_eq!(new_db.list_auto_tag_rules().unwrap().len(), 1);

        let _ = old_state.executor.shutdown_in_place();
        let _ = new_state.executor.shutdown_in_place();
        let _ = std::fs::remove_dir_all(shared_archive_root);
        let _ = std::fs::remove_dir_all(old_portable_root);
        let _ = std::fs::remove_dir_all(new_portable_root);
    }
}
