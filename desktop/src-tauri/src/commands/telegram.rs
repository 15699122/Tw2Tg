//! Tauri commands for the Telegram delivery surface: task/job projections,
//! resume and review decisions, sender lifecycle, credential replacement and
//! endpoint migration.
//!
//! These are thin adapters over `RuntimeState` and the storage/telegram crates.
//! They own no delivery logic; projection wording, classification and transport
//! live in `xarchive-telegram`. Command names, argument shapes and error strings
//! are the registered IPC contract and must not change here.

use serde::Serialize;
use std::sync::Mutex;
use std::time::Duration;
use tauri::State;
use xarchive_storage::Database;

use crate::RuntimeState;

#[derive(Serialize, ts_rs::TS)]
pub(crate) struct TelegramTaskProjection {
    #[ts(type = "number")]
    id: i64,
    bot_identity: String,
    idempotency_key: String,
    message_link: Option<String>,
    reason: Option<String>,
    state: String,
    label: &'static str,
    progress: Option<String>,
}

fn telegram_progress_label(
    state: &RuntimeState,
    row: &xarchive_telegram::OutboxEntry,
) -> Option<String> {
    if row.state != xarchive_telegram::OutboxState::InFlight {
        return None;
    }
    state
        .telegram_progress
        .lock()
        .ok()?
        .get(&row.idempotency_key)
        .map(|stage| match stage {
            xarchive_telegram::UploadStage::Queued => "等待发送".into(),
            xarchive_telegram::UploadStage::CheckingFile => "核验文件".into(),
            xarchive_telegram::UploadStage::Uploading {
                sent_bytes,
                total_bytes,
            } => format!("请求体进度 {sent_bytes}/{total_bytes} 字节（非接收确认）"),
            xarchive_telegram::UploadStage::AwaitingResult => "等待 Bot API 结果".into(),
            xarchive_telegram::UploadStage::Confirmed => "Bot API 已确认（非客户端已读）".into(),
        })
}

#[tauri::command]
pub(crate) fn get_telegram_task_state(
    state: State<'_, Mutex<RuntimeState>>,
    bot_identity: String,
    tweet_row_id: i64,
) -> Result<Vec<TelegramTaskProjection>, String> {
    let state = state.lock().map_err(|_| "runtime unavailable")?;
    let database = state.database.as_ref().ok_or("database unavailable")?;
    database
        .list_outbox_for_tweet(&bot_identity, tweet_row_id)
        .map(|rows| {
            rows.into_iter()
                .map(|row| TelegramTaskProjection {
                    progress: telegram_progress_label(&state, &row),
                    id: row.id,
                    reason: row
                        .unknown_reason
                        .clone()
                        .or_else(|| row.last_error_code.map(|code| format!("API {code}"))),
                    bot_identity: row.bot_identity,
                    idempotency_key: row.idempotency_key,
                    message_link: row
                        .telegram_message_id
                        .as_deref()
                        .and_then(|id| xarchive_telegram::message_link(&row.chat_id, id)),
                    state: row.state.as_str().to_owned(),
                    label: xarchive_telegram::outbox_projection(row.state).label(),
                })
                .collect()
        })
        .map_err(|_| "telegram task state unavailable".into())
}

#[tauri::command]
pub(crate) fn get_telegram_job_state(
    state: State<'_, Mutex<RuntimeState>>,
    tweet_id: String,
) -> Result<Vec<TelegramTaskProjection>, String> {
    let state = state.lock().map_err(|_| "runtime unavailable")?;
    let database = state.database.as_ref().ok_or("database unavailable")?;
    let row_id = database
        .tweet_row_id(&tweet_id)
        .map_err(|_| "tweet unavailable")?;
    database
        .list_all_outbox_for_tweet(row_id)
        .map(|rows| {
            rows.into_iter()
                .map(|row| TelegramTaskProjection {
                    progress: telegram_progress_label(&state, &row),
                    id: row.id,
                    reason: row
                        .unknown_reason
                        .clone()
                        .or_else(|| row.last_error_code.map(|code| format!("API {code}"))),
                    bot_identity: row.bot_identity,
                    idempotency_key: row.idempotency_key,
                    message_link: row
                        .telegram_message_id
                        .as_deref()
                        .and_then(|id| xarchive_telegram::message_link(&row.chat_id, id)),
                    state: row.state.as_str().into(),
                    label: xarchive_telegram::outbox_projection(row.state).label(),
                })
                .collect()
        })
        .map_err(|_| "telegram state unavailable".into())
}

#[tauri::command]
pub(crate) fn confirm_telegram_resume(
    state: State<'_, Mutex<RuntimeState>>,
    generation: i64,
    outbox_ids: Vec<i64>,
) -> Result<(), String> {
    let state = state.lock().map_err(|_| "runtime unavailable")?;
    let database = state.database.as_ref().ok_or("database unavailable")?;
    let (_, candidates) = database
        .telegram_rotation_decision(generation)
        .map_err(|_| "rotation decision unavailable")?
        .ok_or("rotation decision missing")?;
    if outbox_ids.is_empty() || outbox_ids.iter().any(|id| !candidates.contains(id)) {
        return Err("resume request is outside captured rotation candidates".into());
    }
    database
        .authorize_telegram_resume(generation, &outbox_ids, &crate::clock::now_iso())
        .map_err(|_| "resume authorization rejected".to_owned())?;
    if let Some(worker) = state.telegram_worker.as_ref() {
        worker.wake();
    }
    Ok(())
}

#[tauri::command]
pub(crate) fn review_telegram_unknown(
    state: State<'_, Mutex<RuntimeState>>,
    generation: i64,
    outbox_id: i64,
    confirmed: bool,
) -> Result<(), String> {
    let state = state.lock().map_err(|_| "runtime unavailable")?;
    state
        .database
        .as_ref()
        .ok_or("database unavailable")?
        .review_telegram_unknown_for_resend(
            generation,
            outbox_id,
            confirmed,
            &crate::clock::now_iso(),
        )
        .map_err(|_| "review target or credential changed; refresh before reviewing".to_owned())?;
    if let Some(worker) = &state.telegram_worker {
        worker.wake();
    }
    Ok(())
}

#[tauri::command]
pub(crate) fn stop_telegram_sender(state: State<'_, Mutex<RuntimeState>>) -> Result<(), String> {
    let mut state = state.lock().map_err(|_| "runtime unavailable")?;
    if state.stop_telegram_worker(Duration::from_secs(2)) {
        Ok(())
    } else {
        Err("telegram worker still stopping".into())
    }
}

#[tauri::command]
pub(crate) fn save_telegram_settings(
    state: State<'_, Mutex<RuntimeState>>,
    mut settings: crate::config::TelegramConfig,
) -> Result<i64, String> {
    let mut state = state.lock().map_err(|_| "runtime unavailable")?;
    if state.config.telegram.migration_pending {
        return Err("complete the explicit endpoint migration before saving settings".into());
    }
    settings.migration_pending = false;
    if settings.endpoint_mode != state.config.telegram.endpoint_mode
        && state.database.as_ref().is_some_and(|database| {
            database
                .active_telegram_credential_generation()
                .ok()
                .flatten()
                .is_some()
        })
    {
        return Err("active bot endpoint migration requires explicit server logout/close; delete local credential only after completing migration".into());
    }
    settings.validate()?;
    // Clients cannot attest capability or choose the next revision.
    settings.capability = None;
    settings.revision = state.config.telegram.revision;
    settings.record_settings_change();
    if !state.stop_telegram_worker(Duration::from_secs(2)) {
        return Err("telegram worker still stopping".into());
    }
    let paths = crate::portable::PortablePaths::from_root(&state.portable_root);
    let mut candidate = state.config.clone();
    candidate.telegram = settings;
    candidate.save(&paths)?;
    state.config = candidate;
    state.restart_telegram_sender()?;
    crate::commands::migration::maybe_auto_save_migration_snapshot(&mut state, false);
    Ok(state.config.telegram.revision)
}

#[tauri::command]
pub(crate) async fn inspect_telegram_connection(
    state: State<'_, Mutex<RuntimeState>>,
    operation: String,
    confirmed: bool,
) -> Result<String, String> {
    let (store, reference, config, proxy) = {
        let state = state.lock().map_err(|_| "runtime unavailable")?;
        let (_, _, reference) = state
            .database
            .as_ref()
            .ok_or("database unavailable")?
            .active_telegram_credential_generation()
            .map_err(|_| "credential unavailable")?
            .ok_or("credential unavailable")?;
        (
            state
                .telegram_secrets
                .clone()
                .ok_or("platform credential provider unavailable")?,
            reference,
            state.config.telegram.clone(),
            state.telegram_proxy()?,
        )
    };
    let request = crate::telegram_control::diagnostic_request(&operation, confirmed, &config)?;
    tauri::async_runtime::spawn_blocking(move || {
        use xarchive_telegram::{SecretStore, TelegramTransport};
        let token = xarchive_telegram::BotToken::new(store.get(&reference).map_err(|_| "credential unavailable")?.ok_or("credential unavailable")?).map_err(|_| "credential invalid")?;
        let transport = xarchive_telegram::ReqwestTelegramTransport::with_api_endpoint(config.endpoint()?, Duration::from_secs(config.connect_timeout_seconds), proxy).map_err(|_| "transport unavailable")?;
        transport.send(&token, request).map_err(|_| "connection check failed; test message outcome may be unknown; do not automatically repeat")?;
        Ok("Bot API confirmed; client receipt not judged".into())
    }).await.map_err(|_| "connection task unavailable")?
}

#[tauri::command]
pub(crate) async fn migrate_telegram_endpoint(
    state: State<'_, Mutex<RuntimeState>>,
    mut settings: crate::config::TelegramConfig,
    confirmed: bool,
) -> Result<String, String> {
    if !confirmed {
        return Err("explicit migration confirmation required".into());
    }
    settings.validate()?;
    settings.endpoint()?;
    let (store, active, source, proxy, revision) = {
        let mut state = state.lock().map_err(|_| "runtime unavailable")?;
        if state.telegram_migration_busy {
            return Err("migration already running".into());
        }
        if settings.endpoint_mode == state.config.telegram.endpoint_mode
            && settings.api_base == state.config.telegram.api_base
        {
            return Err("select a different endpoint".into());
        }
        let active = state
            .database
            .as_ref()
            .ok_or("database unavailable")?
            .active_telegram_credential_generation()
            .map_err(|_| "credential unavailable")?
            .ok_or("credential unavailable")?;
        let store = state
            .telegram_secrets
            .clone()
            .ok_or("credential provider unavailable")?;
        let proxy = state.telegram_proxy()?;
        if !state.stop_telegram_worker(Duration::from_secs(2)) {
            return Err("sender still stopping".into());
        }
        let source = state.config.telegram.clone();
        let mut paused = state.config.clone();
        paused.telegram.migration_pending = true;
        paused.telegram.enabled = false;
        paused.telegram.record_settings_change();
        paused.save(&crate::portable::PortablePaths::from_root(
            &state.portable_root,
        ))?;
        state.config = paused;
        state.telegram_migration_busy = true;
        (store, active, source, proxy, state.config.telegram.revision)
    };
    let target = settings.clone();
    let expected = active.1.clone();
    let reference = active.2.clone();
    let migration_result = tauri::async_runtime::spawn_blocking(move || {
        use xarchive_telegram::SecretStore;
        let token = xarchive_telegram::BotToken::new(
            store
                .get(&reference)
                .map_err(|_| "credential unavailable")?
                .ok_or("credential unavailable")?,
        )
        .map_err(|_| "credential invalid")?;
        let transport = |config: &crate::config::TelegramConfig| {
            xarchive_telegram::ReqwestTelegramTransport::with_api_endpoint(
                config.endpoint()?,
                Duration::from_secs(config.connect_timeout_seconds),
                proxy.clone(),
            )
            .map_err(|_| "transport unavailable".to_owned())
        };
        crate::telegram_control::migrate(
            &transport(&source)?,
            &transport(&target)?,
            &token,
            source.endpoint_mode,
            &expected,
            true,
        )
    })
    .await
    .map_err(|_| "migration task unavailable; sender stays paused".to_owned());
    let mut state = state.lock().map_err(|_| "runtime unavailable")?;
    state.telegram_migration_busy = false;
    migration_result??;
    let current = state
        .database
        .as_ref()
        .ok_or("database unavailable")?
        .active_telegram_credential_generation()
        .map_err(|_| "credential unavailable")?;
    if current.as_ref() != Some(&active) || state.config.telegram.revision != revision {
        return Err("configuration or credential changed; sender stays paused".into());
    }
    settings.migration_pending = false;
    settings.enabled = false;
    settings.revision = revision;
    settings.record_settings_change();
    let mut candidate = state.config.clone();
    candidate.telegram = settings;
    candidate.save(&crate::portable::PortablePaths::from_root(
        &state.portable_root,
    ))?;
    state.config = candidate;
    Ok("Endpoint verified and saved; sending stays disabled until explicitly enabled".into())
}

#[derive(Serialize, ts_rs::TS)]
pub(crate) struct TelegramRuntimeProjection {
    settings: crate::config::TelegramSettings,
    provider_available: bool,
    sender_running: bool,
    sender_error: Option<String>,
    #[ts(type = "number | null")]
    generation: Option<i64>,
    bot_identity: Option<String>,
    #[ts(type = "number[]")]
    resume_candidates: Vec<i64>,
}

#[tauri::command]
pub(crate) fn get_telegram_settings(
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<TelegramRuntimeProjection, String> {
    use xarchive_telegram::SecretStore;
    let state = state.lock().map_err(|_| "runtime unavailable")?;
    let active = state
        .database
        .as_ref()
        .ok_or("database unavailable")?
        .active_telegram_credential_generation()
        .map_err(|_| "credential state unavailable")?;
    let present = match (&state.telegram_secrets, &active) {
        (Some(store), Some((_, _, reference))) => store
            .get(reference)
            .map_err(|_| "platform credential access failed")?
            .is_some(),
        _ => false,
    };
    let candidates = match active.as_ref() {
        Some((generation, _, _)) => state
            .database
            .as_ref()
            .unwrap()
            .telegram_rotation_decision(*generation)
            .map_err(|_| "rotation state unavailable")?
            .filter(|(policy, _)| policy == "confirm")
            .map(|(_, ids)| ids)
            .unwrap_or_default(),
        None => vec![],
    };
    Ok(TelegramRuntimeProjection {
        settings: state.config.telegram.settings(present),
        provider_available: state.telegram_secrets.is_some(),
        sender_running: state
            .telegram_worker
            .as_ref()
            .is_some_and(|worker| worker.is_running()),
        sender_error: state.telegram_sender_error.clone().or_else(|| {
            state
                .telegram_batch_error
                .lock()
                .ok()
                .and_then(|error| error.clone())
        }),
        generation: active.as_ref().map(|value| value.0),
        bot_identity: active.map(|value| value.1),
        resume_candidates: candidates,
    })
}

#[tauri::command]
pub(crate) fn start_telegram_sender(state: State<'_, Mutex<RuntimeState>>) -> Result<(), String> {
    state
        .lock()
        .map_err(|_| "runtime unavailable")?
        .restart_telegram_sender()
}

#[tauri::command]
pub(crate) async fn replace_telegram_credential(
    state: State<'_, Mutex<RuntimeState>>,
    token: String,
) -> Result<i64, String> {
    let (mut store, database_path, config, proxy, expected) = {
        let state = state.lock().map_err(|_| "runtime unavailable")?;
        let store = state
            .telegram_secrets
            .clone()
            .ok_or("platform credential provider unavailable")?;
        let expected = state
            .database
            .as_ref()
            .ok_or("database unavailable")?
            .active_telegram_credential_generation()
            .map_err(|_| "credential state unavailable")?
            .map(|value| value.0);
        (
            store,
            state.executor.database_path().to_owned(),
            state.config.telegram.clone(),
            state.telegram_proxy()?,
            expected,
        )
    };
    let generation = tauri::async_runtime::spawn_blocking(move || {
        let database =
            Database::open(database_path).map_err(|_| "credential database unavailable")?;
        let transport = xarchive_telegram::ReqwestTelegramTransport::with_api_endpoint(
            config.endpoint()?,
            Duration::from_secs(config.connect_timeout_seconds.max(1)),
            proxy,
        )
        .map_err(|_| "credential transport unavailable")?;
        let mut nonce = [0_u8; 16];
        getrandom::fill(&mut nonce).map_err(|_| "credential reference generation failed")?;
        let reference = format!("xarchive/telegram/{:032x}", u128::from_be_bytes(nonce));
        crate::telegram_send::activate_verified_credential_with_policy(
            &database,
            &mut store,
            &transport,
            &token,
            &reference,
            expected,
            config.credential_rotation_resume_policy,
            &crate::clock::now_iso(),
        )
    })
    .await
    .map_err(|_| "credential task unavailable")??;
    state
        .lock()
        .map_err(|_| "runtime unavailable")?
        .restart_telegram_sender()?;
    Ok(generation)
}

#[tauri::command]
pub(crate) fn delete_telegram_credential(
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<(), String> {
    state
        .lock()
        .map_err(|_| "runtime unavailable")?
        .delete_telegram_secret()
}

#[tauri::command]
pub(crate) fn cancel_telegram_send(
    state: State<'_, Mutex<RuntimeState>>,
    bot_identity: String,
    idempotency_key: String,
) -> Result<bool, String> {
    use xarchive_telegram::TelegramOutboxStore;
    let state = state.lock().map_err(|_| "runtime unavailable")?;
    state
        .database
        .as_ref()
        .ok_or("database unavailable")?
        .cancel_outbox(&bot_identity, &idempotency_key, &crate::clock::now_iso())
        .map_err(|_| "telegram cancellation unavailable".into())
}

#[derive(Debug, Clone, Default, Serialize)]
pub(crate) struct ManualTelegramEnqueueResult {
    pub queued: u32,
    pub skipped: u32,
    pub failed: u32,
    pub errors: Vec<String>,
}

const MAX_MANUAL_ENQUEUE_ERROR_SAMPLES: usize = 5;

fn record_manual_enqueue_failure(
    result: &mut ManualTelegramEnqueueResult,
    tweet_id: &str,
    reason: &str,
) {
    result.failed += 1;
    if result.errors.len() < MAX_MANUAL_ENQUEUE_ERROR_SAMPLES {
        result.errors.push(format!("{tweet_id}: {reason}"));
    }
}

pub(crate) fn enqueue_manual_tweet_ids_into_outbox(
    database: &Database,
    download_root: &std::path::Path,
    telegram: &crate::config::TelegramConfig,
    tweet_ids: &[String],
    now: &str,
) -> Result<ManualTelegramEnqueueResult, String> {
    if !telegram.enabled {
        return Err("Telegram 推送未启用，请先在设置中启用 Telegram。".to_owned());
    }
    let chat_id = telegram.chat_id.trim().to_owned();
    if chat_id.is_empty() {
        return Err("未配置目标 Telegram Chat ID。".to_owned());
    }
    let (_, bot_identity, _) = database
        .active_telegram_credential_generation()
        .map_err(|_| "Telegram 凭据查询失败".to_owned())?
        .ok_or_else(|| "未配置有效的 Telegram Bot 凭据。".to_owned())?;

    let mut result = ManualTelegramEnqueueResult::default();

    for raw_id in tweet_ids {
        let tweet_id = raw_id.trim();
        if tweet_id.is_empty() {
            continue;
        }
        let row_id = match database.tweet_row_id(tweet_id) {
            Ok(id) => id,
            Err(error) => {
                record_manual_enqueue_failure(&mut result, tweet_id, &error.to_string());
                continue;
            }
        };
        if database
            .all_outbox_entries_confirmed_for_tweet(&bot_identity, &chat_id, row_id)
            .unwrap_or(false)
        {
            result.skipped += 1;
            continue;
        }
        let active_ids = database
            .list_active_outbox_ids_for_tweet(&bot_identity, &chat_id, row_id)
            .unwrap_or_default();
        if !active_ids.is_empty() {
            let newly_authorized = database
                .authorize_outbox_ids(&bot_identity, &active_ids, now)
                .unwrap_or(0);
            if newly_authorized > 0 {
                let _ = database.record_or_refresh_manual_telegram_push_job(row_id, tweet_id, now);
                result.queued += 1;
            } else {
                result.skipped += 1;
            }
            continue;
        }
        let detail = match database.get_archived_tweet_detail(tweet_id) {
            Ok(Some(detail)) => detail,
            Ok(None) => {
                record_manual_enqueue_failure(&mut result, tweet_id, "归档详情不存在");
                continue;
            }
            Err(error) => {
                record_manual_enqueue_failure(&mut result, tweet_id, &error.to_string());
                continue;
            }
        };
        let archive_dir_path = download_root.join(&detail.card.archive_directory);
        let merged_metadata: Option<xarchive_core::ArchiveMetadata> = database
            .merged_metadata_json(tweet_id)
            .ok()
            .flatten()
            .and_then(|raw| serde_json::from_str(&raw).ok());
        let mut metadata: xarchive_core::ArchiveMetadata =
            std::fs::read_to_string(archive_dir_path.join("tweet.json"))
                .ok()
                .and_then(|raw| serde_json::from_str(&raw).ok())
                .or_else(|| merged_metadata.clone())
                .unwrap_or_else(|| xarchive_core::ArchiveMetadata {
                    schema_version: 1,
                    tweet_id: detail.card.tweet_id.clone(),
                    url: format!(
                        "https://x.com/{}/status/{}",
                        detail.card.username.as_deref().unwrap_or("i"),
                        detail.card.tweet_id
                    ),
                    author: xarchive_core::ArchiveAuthor {
                        user_id: None,
                        username: detail.card.username.clone(),
                        display_name: detail.card.display_name.clone(),
                    },
                    text: detail.card.text.clone().unwrap_or_default(),
                    created_at: detail.card.created_at.clone(),
                    archived_at: detail.card.archived_at.clone(),
                    tweet_type: "post".to_owned(),
                    reply_to: None,
                    quoted_tweet: None,
                    media: detail
                        .media
                        .iter()
                        .map(|m| xarchive_core::ArchiveMedia {
                            index: u32::try_from(m.media_index).unwrap_or(1),
                            media_id: None,
                            media_type: m.media_type.clone(),
                            file: m.relative_path.clone(),
                            mime_type: None,
                            size_bytes: m
                                .file_size
                                .and_then(|s| u64::try_from(s).ok())
                                .unwrap_or(0),
                            sha256: m.sha256.clone().unwrap_or_default(),
                        })
                        .collect(),
                });
        if metadata
            .created_at
            .as_deref()
            .is_none_or(|value| value.trim().is_empty())
        {
            metadata.created_at = merged_metadata
                .and_then(|m| m.created_at)
                .filter(|value| !value.trim().is_empty())
                .or_else(|| detail.card.created_at.clone());
        }
        if detail.card.local_media_purged_at.is_some() && !metadata.media.is_empty() {
            record_manual_enqueue_failure(
                &mut result,
                tweet_id,
                "本地媒体文件已清理，请先重新下载到本地",
            );
            continue;
        }
        let (resolved_tags, resolved_route) = database
            .resolve_tags_and_route_for_archive_metadata(row_id, &metadata)
            .unwrap_or_default();
        let intent =
            match crate::telegram_send::ArchiveSendIntent::from_archive_metadata_with_tags_and_route(
                row_id,
                detail.card.archive_directory.clone(),
                &metadata,
                &resolved_tags,
                resolved_route.as_ref(),
                telegram,
                &bot_identity,
            ) {
                Ok(intent) => intent,
                Err(error) => {
                    record_manual_enqueue_failure(&mut result, tweet_id, &error);
                    continue;
                }
            };
        if intent.chat_id != chat_id
            && (database
                .all_outbox_entries_confirmed_for_tweet(&bot_identity, &intent.chat_id, row_id)
                .unwrap_or(false)
                || !database
                    .list_active_outbox_ids_for_tweet(&bot_identity, &intent.chat_id, row_id)
                    .unwrap_or_default()
                    .is_empty())
        {
            result.skipped += 1;
            continue;
        }
        match crate::telegram_send::queue_manual_archive_sends(database, &intent, now) {
            Ok(queued_ids) => {
                if queued_ids.is_empty() {
                    result.skipped += 1;
                } else {
                    let _ =
                        database.record_or_refresh_manual_telegram_push_job(row_id, tweet_id, now);
                    result.queued += 1;
                }
            }
            Err(error) => {
                record_manual_enqueue_failure(&mut result, tweet_id, &error);
            }
        }
    }

    Ok(result)
}

fn enqueue_tweet_ids_for_telegram(
    state: &mut RuntimeState,
    tweet_ids: &[String],
) -> Result<ManualTelegramEnqueueResult, String> {
    let database = state
        .database
        .as_ref()
        .ok_or_else(|| "database unavailable".to_owned())?;
    let now = crate::clock::now_iso();
    let result = enqueue_manual_tweet_ids_into_outbox(
        database,
        &state.download_root,
        &state.config.telegram,
        tweet_ids,
        &now,
    )?;
    if result.queued > 0 {
        let _ = state.restart_telegram_sender();
    }
    Ok(result)
}

#[tauri::command]
pub(crate) fn enqueue_manual_telegram_send(
    state: State<'_, Mutex<RuntimeState>>,
    tweet_ids: Vec<String>,
) -> Result<ManualTelegramEnqueueResult, String> {
    let mut guard = state.lock().map_err(|_| "runtime unavailable")?;
    enqueue_tweet_ids_for_telegram(&mut guard, &tweet_ids)
}

#[tauri::command]
pub(crate) fn enqueue_unsent_telegram_sends(
    state: State<'_, Mutex<RuntimeState>>,
    limit: Option<u32>,
) -> Result<ManualTelegramEnqueueResult, String> {
    let mut guard = state.lock().map_err(|_| "runtime unavailable")?;
    let chat_id = guard.config.telegram.chat_id.trim().to_owned();
    let bot_identity = guard
        .database
        .as_ref()
        .ok_or_else(|| "database unavailable".to_owned())?
        .active_telegram_credential_generation()
        .map_err(|_| "Telegram 凭据查询失败".to_owned())?
        .map(|(_, identity, _)| identity);
    let ids = guard
        .database
        .as_ref()
        .ok_or_else(|| "database unavailable".to_owned())?
        .list_unsent_archived_tweet_ids(
            bot_identity.as_deref(),
            if chat_id.is_empty() {
                None
            } else {
                Some(chat_id.as_str())
            },
            limit.unwrap_or(200),
        )
        .map_err(|error| error.to_string())?;
    enqueue_tweet_ids_for_telegram(&mut guard, &ids)
}

#[derive(Debug, Clone, Serialize, Default, ts_rs::TS)]
pub(crate) struct ManualLocalMediaPurgePreview {
    #[ts(type = "number")]
    pub eligible_tweets: u64,
    #[ts(type = "number")]
    pub existing_files: u64,
    #[ts(type = "number")]
    pub reclaimable_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Default, ts_rs::TS)]
pub(crate) struct ManualLocalMediaPurgeResult {
    #[ts(type = "number")]
    pub purged_tweets: u64,
    #[ts(type = "number")]
    pub deleted_files: u64,
    #[ts(type = "number")]
    pub freed_bytes: u64,
    #[ts(type = "number")]
    pub skipped_tweets: u64,
}

fn is_safe_archive_relative_path(path: &std::path::Path) -> bool {
    !path.as_os_str().is_empty()
        && !path.is_absolute()
        && !path.components().any(|component| {
            matches!(
                component,
                std::path::Component::ParentDir
                    | std::path::Component::RootDir
                    | std::path::Component::Prefix(_)
            )
        })
}

fn resolve_telegram_cleanup_scope(
    state: &RuntimeState,
    database: &xarchive_storage::Database,
) -> Result<(Option<String>, Option<String>), String> {
    let chat_id = state.config.telegram.chat_id.trim();
    let chat_scope = if chat_id.is_empty() {
        None
    } else {
        Some(chat_id.to_owned())
    };
    let bot_identity = database
        .active_telegram_credential_generation()
        .map_err(|_| "Telegram 凭据查询失败".to_owned())?
        .map(|(_, identity, _)| identity);
    Ok((bot_identity, chat_scope))
}

#[tauri::command]
pub(crate) fn inspect_confirmed_telegram_local_media(
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<ManualLocalMediaPurgePreview, String> {
    let guard = state.lock().map_err(|_| "runtime unavailable".to_owned())?;
    let database = guard
        .database
        .as_ref()
        .ok_or_else(|| "database unavailable".to_owned())?;
    let Ok(canonical_root) = std::fs::canonicalize(&guard.download_root) else {
        return Ok(ManualLocalMediaPurgePreview::default());
    };
    let (bot_identity, chat_scope) = resolve_telegram_cleanup_scope(&guard, database)?;
    let candidates = database
        .list_confirmed_unpurged_telegram_tweet_rows(bot_identity.as_deref(), chat_scope.as_deref())
        .map_err(|error| error.to_string())?;
    let mut seen_tweets = std::collections::HashSet::new();
    let mut preview = ManualLocalMediaPurgePreview::default();
    for (tweet_row_id, row_bot, row_chat) in candidates {
        if !seen_tweets.insert(tweet_row_id) {
            continue;
        }
        let Ok(true) =
            database.all_outbox_entries_confirmed_for_tweet(&row_bot, &row_chat, tweet_row_id)
        else {
            continue;
        };
        let Ok((_archive_dir, media_rel_paths)) =
            database.list_media_paths_for_tweet_row(tweet_row_id)
        else {
            continue;
        };
        let mut tweet_files = 0u64;
        let mut tweet_bytes = 0u64;
        for rel_path in &media_rel_paths {
            let rel = std::path::Path::new(rel_path.trim());
            if !is_safe_archive_relative_path(rel) {
                continue;
            }
            let candidate = guard.download_root.join(rel);
            if !candidate.exists() {
                continue;
            }
            if let Ok(canonical_file) = std::fs::canonicalize(&candidate)
                && canonical_file.starts_with(&canonical_root)
                && canonical_file.is_file()
            {
                tweet_files += 1;
                if let Ok(meta) = std::fs::metadata(&canonical_file) {
                    tweet_bytes = tweet_bytes.saturating_add(meta.len());
                }
            }
        }
        if tweet_files > 0 {
            preview.eligible_tweets += 1;
            preview.existing_files += tweet_files;
            preview.reclaimable_bytes = preview.reclaimable_bytes.saturating_add(tweet_bytes);
        }
    }
    Ok(preview)
}

#[tauri::command]
pub(crate) fn purge_confirmed_telegram_local_media(
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<ManualLocalMediaPurgeResult, String> {
    let guard = state.lock().map_err(|_| "runtime unavailable".to_owned())?;
    let database = guard
        .database
        .as_ref()
        .ok_or_else(|| "database unavailable".to_owned())?;
    let canonical_root = std::fs::canonicalize(&guard.download_root)
        .map_err(|_| "下载目录不可用或不存在".to_owned())?;
    let (bot_identity, chat_scope) = resolve_telegram_cleanup_scope(&guard, database)?;
    let candidates = database
        .list_confirmed_unpurged_telegram_tweet_rows(bot_identity.as_deref(), chat_scope.as_deref())
        .map_err(|error| error.to_string())?;
    let now = crate::clock::now_iso();
    let mut seen_tweets = std::collections::HashSet::new();
    let mut result = ManualLocalMediaPurgeResult::default();
    for (tweet_row_id, row_bot, row_chat) in candidates {
        if !seen_tweets.insert(tweet_row_id) {
            continue;
        }
        let Ok(true) =
            database.all_outbox_entries_confirmed_for_tweet(&row_bot, &row_chat, tweet_row_id)
        else {
            result.skipped_tweets += 1;
            continue;
        };
        let Ok((archive_dir, media_rel_paths)) =
            database.list_media_paths_for_tweet_row(tweet_row_id)
        else {
            result.skipped_tweets += 1;
            continue;
        };
        let mut removed_for_tweet = 0u64;
        let mut freed_for_tweet = 0u64;
        for rel_path in &media_rel_paths {
            let rel = std::path::Path::new(rel_path.trim());
            if !is_safe_archive_relative_path(rel) {
                continue;
            }
            let candidate = guard.download_root.join(rel);
            if !candidate.exists() {
                continue;
            }
            if let Ok(canonical_file) = std::fs::canonicalize(&candidate)
                && canonical_file.starts_with(&canonical_root)
                && canonical_file.is_file()
            {
                let file_len = std::fs::metadata(&canonical_file)
                    .map(|meta| meta.len())
                    .unwrap_or(0);
                if std::fs::remove_file(&canonical_file).is_ok() {
                    removed_for_tweet += 1;
                    freed_for_tweet = freed_for_tweet.saturating_add(file_len);
                }
            }
        }
        if let Some(dir_str) = archive_dir
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let rel_dir = std::path::Path::new(dir_str);
            if is_safe_archive_relative_path(rel_dir)
                && let Ok(mut current) = std::fs::canonicalize(guard.download_root.join(rel_dir))
            {
                while current.starts_with(&canonical_root) && current != canonical_root {
                    if std::fs::remove_dir(&current).is_err() {
                        break;
                    }
                    let Some(parent) = current.parent() else {
                        break;
                    };
                    current = parent.to_path_buf();
                }
            }
        }
        if removed_for_tweet > 0 {
            let _ = database.mark_tweet_local_media_purged(tweet_row_id, &now);
            result.purged_tweets += 1;
            result.deleted_files += removed_for_tweet;
            result.freed_bytes = result.freed_bytes.saturating_add(freed_for_tweet);
        } else {
            result.skipped_tweets += 1;
        }
    }
    Ok(result)
}
