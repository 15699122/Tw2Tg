//! Action and overview Tauri commands for Batch 3 reconciliation:
//! - `enqueue_reconcile_retry_jobs`: inject missing/partial assets into the
//!   existing Telegram outbox queue with local-disk precheck, double-click
//!   idempotency, and 429 rate-limit pause preservation.
//! - `get_reconcile_overview`: single-call initial state for the health-check UI.
//! - Watch directory status/config/manual-scan commands.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, State};
use xarchive_core::{ISSUE_RESOLUTION_QUEUED_RETRY, ReconcileRetryCandidate};
use xarchive_storage::{
    Database, LOCAL_STATE_CORRUPTED, LOCAL_STATE_MISSING, MediaAssetRecord,
    build_reconcile_retry_candidates, resolve_asset_path,
};
use xarchive_telegram::{
    MediaKind, PlannedMediaItem, TELEGRAM_CAPTION_LIMIT, UploadMode, plan_media_sends,
    plan_text_send,
};

use crate::RuntimeState;
use crate::clock::now_iso;
use crate::commands::open_batch_database;
use crate::commands::reconcile::ReconcileRunSummary;
use crate::config::TelegramConfig;
use crate::reconcile_watcher::{
    ReconcileExportDetectedEvent, ReconcileWatchConfig, ReconcileWatchStatus, ReconcileWatcher,
};

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
pub(crate) struct SkippedMissingLocalItem {
    #[ts(type = "number")]
    pub issue_id: i64,
    pub tweet_id: String,
    #[ts(type = "Array<number>")]
    pub media_asset_ids: Vec<i64>,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
pub(crate) struct EnqueueReconcileRetryResult {
    #[ts(type = "number")]
    pub enqueued_count: usize,
    #[ts(type = "number")]
    pub reused_existing_count: usize,
    pub skipped_missing_local: Vec<SkippedMissingLocalItem>,
    #[ts(type = "Array<number>")]
    pub queued_job_ids: Vec<i64>,
    pub queue_is_rate_limited: bool,
    pub rate_limit_resume_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
pub(crate) struct ReconcileOverviewDto {
    #[ts(type = "number")]
    pub legacy_unverified_count: usize,
    pub configured_chat_id: Option<String>,
    pub latest_run: Option<ReconcileRunSummary>,
    pub queue_is_rate_limited: bool,
    pub rate_limit_resume_at: Option<String>,
    pub watch_config: ReconcileWatchConfig,
    pub watch_status: ReconcileWatchStatus,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
pub(crate) struct ReconcileWatchScanResult {
    pub detected: bool,
    pub event: Option<ReconcileExportDetectedEvent>,
    pub status: ReconcileWatchStatus,
}

fn asset_exists_and_non_empty(archive_root: &Path, asset: &MediaAssetRecord) -> bool {
    if matches!(
        asset.local_state.as_str(),
        LOCAL_STATE_MISSING | LOCAL_STATE_CORRUPTED
    ) {
        return false;
    }
    let Some(rel) = asset.local_rel_path.as_deref() else {
        return false;
    };
    let Ok(full_path) = resolve_asset_path(archive_root, rel) else {
        return false;
    };
    match std::fs::metadata(&full_path) {
        Ok(meta) => meta.is_file() && meta.len() > 0,
        Err(_) => false,
    }
}

fn media_kind_for_asset(asset: &MediaAssetRecord, upload_mode: UploadMode) -> MediaKind {
    if upload_mode == UploadMode::OriginalFile {
        return MediaKind::Document;
    }
    match asset.media_type.as_str() {
        "photo" | "image" => MediaKind::Photo,
        "video" | "gif" | "animated_gif" => MediaKind::Video,
        _ => MediaKind::Document,
    }
}

fn format_tweet_caption(database: &Database, tweet_id: &str) -> Option<String> {
    let detail = database
        .get_archived_tweet_detail(tweet_id)
        .ok()
        .flatten()?;
    let url = format!(
        "https://x.com/{}/status/{}",
        detail.card.username.as_deref().unwrap_or("i"),
        detail.card.tweet_id
    );
    let tags = database
        .tweet_row_id(tweet_id)
        .ok()
        .and_then(|row_id| database.list_tweet_tags(row_id).ok())
        .unwrap_or_default();
    let tag_refs: Vec<&str> = tags.iter().map(String::as_str).collect();
    let text = xarchive_telegram::format_metadata(&xarchive_telegram::MetadataInput {
        tweet_id: &detail.card.tweet_id,
        url: &url,
        username: detail.card.username.as_deref(),
        display_name: detail.card.display_name.as_deref(),
        created_at: detail.card.created_at.as_deref(),
        text: detail.card.text.as_deref().unwrap_or(""),
        tags: &tag_refs,
    });
    if text.trim().is_empty() {
        None
    } else {
        Some(text)
    }
}

#[allow(clippy::too_many_arguments)]
fn build_reconcile_outbox_entries(
    database: &Database,
    telegram: &TelegramConfig,
    bot_identity: &str,
    run_id: i64,
    tweet_row_id: i64,
    tweet_id: &str,
    chat_id: &str,
    valid_assets: &[&MediaAssetRecord],
    now: &str,
) -> Result<Vec<xarchive_telegram::NewOutboxEntry>, String> {
    let archive_dir = database
        .get_archived_tweet_detail(tweet_id)
        .ok()
        .flatten()
        .map(|d| d.card.archive_directory)
        .filter(|dir| !dir.trim().is_empty())
        .or_else(|| {
            valid_assets
                .first()
                .and_then(|a| a.local_rel_path.as_deref())
                .and_then(|rel| Path::new(rel).parent())
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .filter(|dir| !dir.trim().is_empty())
        })
        .unwrap_or_default();

    let mut media_items = Vec::with_capacity(valid_assets.len());
    for asset in valid_assets {
        let Some(rel) = asset.local_rel_path.as_deref() else {
            continue;
        };
        let rel_path = PathBuf::from(rel);
        let file_name = rel_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("media")
            .to_owned();
        media_items.push(PlannedMediaItem {
            media_kind: media_kind_for_asset(asset, telegram.upload_mode),
            file_path: rel_path,
            file_name,
            mime_type: None,
            caption: None,
            content_sha256: asset.sha256.clone(),
            size_bytes: asset.file_size.and_then(|s| u64::try_from(s).ok()),
        });
    }

    let caption = format_tweet_caption(database, tweet_id);
    let mut plans = Vec::new();
    let merged_caption = caption
        .as_deref()
        .is_some_and(|c| !c.trim().is_empty() && c.chars().count() <= TELEGRAM_CAPTION_LIMIT)
        && !media_items.is_empty();
    if merged_caption {
        media_items[0].caption = caption.clone();
    } else if let Some(text) = caption.as_deref().filter(|c| !c.trim().is_empty()) {
        for (idx, chunk) in xarchive_telegram::split_for_telegram(text)
            .iter()
            .enumerate()
        {
            plans.push(plan_text_send(
                chat_id.to_owned(),
                telegram.message_thread_id,
                chunk,
                format!("reconcile-run-{run_id}:tweet-{tweet_row_id}:metadata:{idx}"),
            ));
        }
    }

    plans.extend(plan_media_sends(
        chat_id.to_owned(),
        telegram.message_thread_id,
        media_items,
        &format!("reconcile-run-{run_id}:tweet-{tweet_row_id}:media"),
    ));

    let mut entries = Vec::with_capacity(plans.len());
    for (order, plan) in plans.iter().enumerate() {
        let entry = plan
            .to_outbox_entry(
                bot_identity,
                &archive_dir,
                Some(tweet_row_id),
                telegram.revision,
                3,
                order as i64,
                now,
            )
            .map_err(|e| e.to_string())?;
        entries.push(entry);
    }
    Ok(entries)
}

/// Core testable implementation of `enqueue_reconcile_retry_jobs`.
pub(crate) fn enqueue_reconcile_retry_jobs_core(
    database: &Database,
    archive_root: &Path,
    telegram: &TelegramConfig,
    run_id: i64,
    issue_ids: Option<&[i64]>,
    download_queue_paused: bool,
    now: &str,
) -> Result<EnqueueReconcileRetryResult, String> {
    if !telegram.enabled {
        return Err("Telegram 推送未启用，请先在 Telegram 页面启用推送后再补传。".to_owned());
    }
    let (_, bot_identity, _) = database
        .active_telegram_credential_generation()
        .map_err(|_| "Telegram 凭据查询失败".to_owned())?
        .ok_or_else(|| "未配置有效的 Telegram Bot 凭据，无法补传。".to_owned())?;

    let candidates: Vec<ReconcileRetryCandidate> =
        build_reconcile_retry_candidates(database, run_id, issue_ids).map_err(|e| e.to_string())?;

    let rate_limit_resume_at = database
        .active_telegram_rate_limit_resume_at(now)
        .map_err(|e| e.to_string())?;
    let queue_is_rate_limited = rate_limit_resume_at.is_some() || download_queue_paused;

    let mut enqueued_count = 0usize;
    let mut reused_existing_count = 0usize;
    let mut skipped_missing_local = Vec::new();
    let mut queued_job_ids = Vec::new();
    let mut queued_issue_ids = Vec::new();
    let mut seen_tweets: HashMap<(String, String), Vec<i64>> = HashMap::new();

    for candidate in candidates {
        let Ok(tweet_row_id) = database.tweet_row_id(&candidate.tweet_id) else {
            skipped_missing_local.push(SkippedMissingLocalItem {
                issue_id: candidate.issue_id,
                tweet_id: candidate.tweet_id,
                media_asset_ids: candidate.missing_media_asset_ids,
                reason: "本地数据库已不存在该推文记录".to_owned(),
            });
            continue;
        };

        let all_assets = database
            .list_media_assets_for_tweet(&candidate.tweet_id)
            .map_err(|e| e.to_string())?;
        let target_set: HashSet<i64> = candidate.missing_media_asset_ids.iter().copied().collect();
        let target_assets: Vec<&MediaAssetRecord> = if target_set.is_empty() {
            all_assets.iter().collect()
        } else {
            all_assets
                .iter()
                .filter(|asset| target_set.contains(&asset.id))
                .collect()
        };

        let mut valid_assets = Vec::new();
        let mut missing_local_ids = Vec::new();
        for asset in target_assets {
            if asset_exists_and_non_empty(archive_root, asset) {
                valid_assets.push(asset);
            } else {
                missing_local_ids.push(asset.id);
            }
        }
        if !missing_local_ids.is_empty() {
            skipped_missing_local.push(SkippedMissingLocalItem {
                issue_id: candidate.issue_id,
                tweet_id: candidate.tweet_id.clone(),
                media_asset_ids: missing_local_ids,
                reason: "本地磁盘文件缺失或已损坏（0 字节），已跳过补传".to_owned(),
            });
        }
        if valid_assets.is_empty() {
            continue;
        }

        let target_chat_id = if candidate.chat_id.trim().is_empty() {
            telegram.chat_id.trim().to_owned()
        } else {
            candidate.chat_id.clone()
        };
        let key = (candidate.tweet_id.clone(), target_chat_id.clone());
        if let Some(existing_ids) = seen_tweets.get(&key) {
            reused_existing_count += 1;
            queued_job_ids.extend(existing_ids.iter().copied());
            queued_issue_ids.push(candidate.issue_id);
            continue;
        }

        let active_existing = database
            .list_active_outbox_ids_for_tweet(&bot_identity, &target_chat_id, tweet_row_id)
            .map_err(|e| e.to_string())?;
        if !active_existing.is_empty() {
            reused_existing_count += 1;
            queued_job_ids.extend(active_existing.iter().copied());
            seen_tweets.insert(key, active_existing);
            queued_issue_ids.push(candidate.issue_id);
            continue;
        }

        let entries = build_reconcile_outbox_entries(
            database,
            telegram,
            &bot_identity,
            run_id,
            tweet_row_id,
            &candidate.tweet_id,
            &target_chat_id,
            &valid_assets,
            now,
        )?;
        let ids = database
            .enqueue_authorized_outbox_entries(entries, rate_limit_resume_at.as_deref(), now)
            .map_err(|e| e.to_string())?;
        enqueued_count += 1;
        queued_job_ids.extend(ids.iter().copied());
        seen_tweets.insert(key, ids);
        queued_issue_ids.push(candidate.issue_id);
    }

    if !queued_issue_ids.is_empty() {
        database
            .update_reconcile_issue_resolution(&queued_issue_ids, ISSUE_RESOLUTION_QUEUED_RETRY)
            .map_err(|e| e.to_string())?;
    }

    Ok(EnqueueReconcileRetryResult {
        enqueued_count,
        reused_existing_count,
        skipped_missing_local,
        queued_job_ids,
        queue_is_rate_limited,
        rate_limit_resume_at,
    })
}

#[tauri::command]
pub(crate) fn enqueue_reconcile_retry_jobs(
    state: State<'_, Mutex<RuntimeState>>,
    run_id: i64,
    issue_ids: Option<Vec<i64>>,
) -> Result<EnqueueReconcileRetryResult, String> {
    let mut guard = state.lock().map_err(|_| "runtime unavailable".to_owned())?;
    let database = open_batch_database(&guard)?;
    let now = now_iso();
    let download_paused = crate::executor::current_queue_pause_state().paused;
    let result = enqueue_reconcile_retry_jobs_core(
        &database,
        &guard.download_root,
        &guard.config.telegram,
        run_id,
        issue_ids.as_deref(),
        download_paused,
        &now,
    )?;
    if result.enqueued_count > 0 && !result.queue_is_rate_limited {
        if let Some(worker) = guard.telegram_worker.as_ref() {
            worker.wake();
        } else {
            let _ = guard.restart_telegram_sender();
        }
    }
    Ok(result)
}

#[tauri::command]
pub(crate) fn get_reconcile_overview(
    state: State<'_, Mutex<RuntimeState>>,
    watcher: State<'_, ReconcileWatcher>,
) -> Result<ReconcileOverviewDto, String> {
    let (database, configured_chat_id, watch_config) = {
        let guard = state.lock().map_err(|_| "runtime unavailable".to_owned())?;
        let db = open_batch_database(&guard)?;
        let chat = guard.config.telegram.chat_id.trim();
        (
            db,
            if chat.is_empty() {
                None
            } else {
                Some(chat.to_owned())
            },
            guard.config.reconcile_watch.clone(),
        )
    };
    let now = now_iso();
    let legacy_unverified_count = database
        .count_legacy_unverified_tg_tweets()
        .map_err(|e| e.to_string())?
        .max(0) as usize;
    let latest_run = database
        .list_reconcile_runs(1)
        .map_err(|e| e.to_string())?
        .into_iter()
        .next()
        .map(|run| {
            let missing_local = database
                .count_reconcile_missing_local_by_run(&[run.id])
                .ok()
                .and_then(|map| map.get(&run.id).copied())
                .unwrap_or(0);
            ReconcileRunSummary::from_record(run, missing_local)
        });
    let rate_limit_resume_at = database
        .active_telegram_rate_limit_resume_at(&now)
        .map_err(|e| e.to_string())?;
    let queue_is_rate_limited =
        rate_limit_resume_at.is_some() || crate::executor::current_queue_pause_state().paused;
    let watch_status = watcher.status();

    Ok(ReconcileOverviewDto {
        legacy_unverified_count,
        configured_chat_id,
        latest_run,
        queue_is_rate_limited,
        rate_limit_resume_at,
        watch_config,
        watch_status,
    })
}

#[tauri::command]
pub(crate) fn get_reconcile_watch_status(
    watcher: State<'_, ReconcileWatcher>,
) -> Result<ReconcileWatchStatus, String> {
    Ok(watcher.status())
}

#[tauri::command]
pub(crate) fn update_reconcile_watch_config(
    app: AppHandle,
    state: State<'_, Mutex<RuntimeState>>,
    watcher: State<'_, ReconcileWatcher>,
    mut config: ReconcileWatchConfig,
) -> Result<ReconcileWatchStatus, String> {
    config.validate()?;
    {
        let mut guard = state.lock().map_err(|_| "runtime unavailable".to_owned())?;
        let paths = crate::portable::PortablePaths::from_root(&guard.portable_root);
        let mut candidate = guard.config.clone();
        candidate.reconcile_watch = config.clone();
        candidate.save(&paths)?;
        guard.config = candidate;
    }
    Ok(watcher.update_config(app, config))
}

#[tauri::command]
pub(crate) fn scan_reconcile_watch_dir_now(
    app: AppHandle,
    watcher: State<'_, ReconcileWatcher>,
) -> Result<ReconcileWatchScanResult, String> {
    let event = watcher.scan_now(&app)?;
    let status = watcher.status();
    Ok(ReconcileWatchScanResult {
        detected: event.is_some(),
        event,
        status,
    })
}

#[cfg(test)]
#[path = "reconcile_actions_tests.rs"]
mod tests;
