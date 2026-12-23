//! In-place Telegram caption/text tag backfill for already-published messages.
//!
//! Uses the v0.5.0 `tg_deliveries` ledger (`is_caption_carrier = 1`, `active`)
//! together with Bot API `editMessageCaption` / `editMessageText` so users can
//! retroactively apply author/auto tags (and refreshed `created_at` formatting)
//! to historical channel posts without re-uploading media.

use std::sync::Mutex;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::State;
use xarchive_storage::{Database, TelegramCaptionSyncTarget};
use xarchive_telegram::{
    BotToken, EditMessageCaptionRequest, EditMessageTextRequest, MetadataInput,
    ReqwestTelegramTransport, SecretStore, TELEGRAM_CAPTION_LIMIT, TELEGRAM_TEXT_LIMIT,
    TelegramRequest, TelegramTransport, fit_telegram_caption,
};

use crate::RuntimeState;
use crate::clock::now_iso;

use super::open_batch_database;

const DEFAULT_SYNC_LIMIT: usize = 200;
const MAX_SYNC_LIMIT: usize = 1000;
const DEFAULT_EDIT_PACE_MS: u64 = 350;
const MAX_FAILED_SAMPLES: usize = 20;

#[derive(Debug, Clone, Deserialize, ts_rs::TS)]
pub(crate) struct TelegramTagSyncRequest {
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default = "default_true")]
    pub only_with_tags: bool,
    #[serde(default = "default_true")]
    pub reapply_rules_first: bool,
    #[serde(default)]
    pub force: bool,
    #[serde(default)]
    #[ts(type = "number | null")]
    pub limit: Option<usize>,
}

impl Default for TelegramTagSyncRequest {
    fn default() -> Self {
        Self {
            username: None,
            only_with_tags: true,
            reapply_rules_first: true,
            force: false,
            limit: None,
        }
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
pub(crate) struct TelegramTagSyncSample {
    pub tweet_id: String,
    pub username: Option<String>,
    #[ts(type = "number")]
    pub message_id: i64,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
pub(crate) struct TelegramTagSyncPreview {
    pub configured_chat_id: Option<String>,
    #[ts(type = "number")]
    pub total_targets: usize,
    #[ts(type = "number")]
    pub pending_targets: usize,
    #[ts(type = "number")]
    pub already_synced_targets: usize,
    #[ts(type = "number")]
    pub legacy_unverified_count: usize,
    pub samples: Vec<TelegramTagSyncSample>,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
pub(crate) struct TelegramTagSyncFailure {
    pub tweet_id: String,
    #[ts(type = "number")]
    pub message_id: i64,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
pub(crate) struct TelegramTagSyncReport {
    pub chat_id: String,
    #[ts(type = "number")]
    pub rules_attached: u64,
    #[ts(type = "number")]
    pub scanned: usize,
    #[ts(type = "number")]
    pub updated: usize,
    #[ts(type = "number")]
    pub unchanged: usize,
    #[ts(type = "number")]
    pub skipped_already_synced: usize,
    #[ts(type = "number")]
    pub failed: usize,
    pub rate_limited: bool,
    #[ts(type = "number | null")]
    pub retry_after_seconds: Option<u64>,
    pub failed_samples: Vec<TelegramTagSyncFailure>,
}

pub(crate) fn build_target_caption(target: &TelegramCaptionSyncTarget) -> String {
    let url = if target.url.trim().is_empty() {
        format!(
            "https://x.com/{}/status/{}",
            target.username.as_deref().unwrap_or("i"),
            target.tweet_id
        )
    } else {
        target.url.clone()
    };
    let tag_refs: Vec<&str> = target.tags.iter().map(String::as_str).collect();
    let max_chars = if target.upload_mode == "text" {
        TELEGRAM_TEXT_LIMIT
    } else {
        TELEGRAM_CAPTION_LIMIT
    };
    fit_telegram_caption(
        &MetadataInput {
            tweet_id: &target.tweet_id,
            url: &url,
            username: target.username.as_deref(),
            display_name: target.display_name.as_deref(),
            created_at: target.created_at.as_deref(),
            text: &target.text,
            tags: &tag_refs,
        },
        max_chars,
    )
}

/// Stable short fingerprint for the rendered caption so repeated runs skip
/// messages whose caption + tags have not changed.
pub(crate) fn caption_version_fingerprint(caption: &str) -> String {
    // 64-bit FNV-1a over UTF-8 bytes — fast, deterministic, zero extra deps.
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in caption.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("v0.5.0-tag-sync:{hash:016x}")
}

fn configured_chat_id(state: &RuntimeState) -> Option<String> {
    let trimmed = state.config.telegram.chat_id.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

#[tauri::command]
pub(crate) fn preview_telegram_tag_sync(
    username: Option<String>,
    only_with_tags: Option<bool>,
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<TelegramTagSyncPreview, String> {
    let guard = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    let db = open_batch_database(&guard)?;
    let chat_id = configured_chat_id(&guard);
    let legacy_unverified_count = usize::try_from(
        db.count_legacy_unverified_tg_tweets()
            .map_err(|error| error.to_string())?
            .max(0),
    )
    .unwrap_or(0);
    let Some(chat_id_str) = chat_id.as_deref() else {
        return Ok(TelegramTagSyncPreview {
            configured_chat_id: None,
            total_targets: 0,
            pending_targets: 0,
            already_synced_targets: 0,
            legacy_unverified_count,
            samples: Vec::new(),
        });
    };
    let targets = db
        .list_telegram_caption_sync_targets(
            chat_id_str,
            username.as_deref(),
            only_with_tags.unwrap_or(true),
        )
        .map_err(|error| error.to_string())?;
    let mut pending_targets = 0_usize;
    let mut already_synced_targets = 0_usize;
    let mut samples = Vec::new();
    for target in &targets {
        let desired_ver = caption_version_fingerprint(&build_target_caption(target));
        if target.caption_template_ver.as_deref() == Some(desired_ver.as_str()) {
            already_synced_targets += 1;
        } else {
            pending_targets += 1;
            if samples.len() < 5 {
                samples.push(TelegramTagSyncSample {
                    tweet_id: target.tweet_id.clone(),
                    username: target.username.clone(),
                    message_id: target.message_id,
                    tags: target.tags.clone(),
                });
            }
        }
    }
    Ok(TelegramTagSyncPreview {
        configured_chat_id: chat_id,
        total_targets: targets.len(),
        pending_targets,
        already_synced_targets,
        legacy_unverified_count,
        samples,
    })
}

pub(crate) fn execute_telegram_tag_sync(
    database: &Database,
    transport: &dyn TelegramTransport,
    token: &BotToken,
    chat_id: &str,
    request: &TelegramTagSyncRequest,
    now: &str,
    pace: Duration,
) -> Result<TelegramTagSyncReport, String> {
    let rules_attached = if request.reapply_rules_first {
        database
            .reapply_auto_tag_rules(now)
            .map_err(|error| error.to_string())?
            .attached
    } else {
        0
    };
    let targets = database
        .list_telegram_caption_sync_targets(
            chat_id,
            request.username.as_deref(),
            request.only_with_tags,
        )
        .map_err(|error| error.to_string())?;
    let limit = request
        .limit
        .unwrap_or(DEFAULT_SYNC_LIMIT)
        .clamp(1, MAX_SYNC_LIMIT);

    let mut report = TelegramTagSyncReport {
        chat_id: chat_id.to_owned(),
        rules_attached,
        scanned: 0,
        updated: 0,
        unchanged: 0,
        skipped_already_synced: 0,
        failed: 0,
        rate_limited: false,
        retry_after_seconds: None,
        failed_samples: Vec::new(),
    };

    let mut api_calls = 0_usize;
    for target in targets {
        if report.updated + report.unchanged + report.failed >= limit {
            break;
        }
        report.scanned += 1;
        let caption = build_target_caption(&target);
        let desired_ver = caption_version_fingerprint(&caption);
        if !request.force && target.caption_template_ver.as_deref() == Some(desired_ver.as_str()) {
            report.skipped_already_synced += 1;
            continue;
        }
        if api_calls > 0 && !pace.is_zero() {
            std::thread::sleep(pace);
        }
        api_calls += 1;

        let build_req = || {
            if target.upload_mode == "text" {
                TelegramRequest::EditMessageText(EditMessageTextRequest {
                    chat_id: target.chat_id.clone(),
                    message_id: target.message_id,
                    text: caption.clone(),
                })
            } else {
                TelegramRequest::EditMessageCaption(EditMessageCaptionRequest {
                    chat_id: target.chat_id.clone(),
                    message_id: target.message_id,
                    caption: caption.clone(),
                })
            }
        };

        let mut outcome = transport.send(token, build_req());
        if let Err(ref error) = outcome
            && let Some(retry_after) = error.retry_after_seconds()
            && retry_after <= 15
        {
            if !pace.is_zero() {
                std::thread::sleep(Duration::from_secs(retry_after));
            }
            outcome = transport.send(token, build_req());
        }

        match outcome {
            Ok(_) => {
                report.updated += 1;
                let _ = database.update_tg_delivery_caption_version(
                    target.delivery_id,
                    &desired_ver,
                    now,
                );
            }
            Err(error) if error.is_message_not_modified() => {
                report.unchanged += 1;
                let _ = database.update_tg_delivery_caption_version(
                    target.delivery_id,
                    &desired_ver,
                    now,
                );
            }
            Err(error) => {
                if let Some(retry_after) = error.retry_after_seconds() {
                    report.rate_limited = true;
                    report.retry_after_seconds = Some(retry_after);
                    break;
                }
                report.failed += 1;
                if report.failed_samples.len() < MAX_FAILED_SAMPLES {
                    report.failed_samples.push(TelegramTagSyncFailure {
                        tweet_id: target.tweet_id.clone(),
                        message_id: target.message_id,
                        reason: error.to_string(),
                    });
                }
            }
        }
    }

    Ok(report)
}

#[tauri::command]
pub(crate) async fn sync_telegram_tags(
    request: Option<TelegramTagSyncRequest>,
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<TelegramTagSyncReport, String> {
    let request = request.unwrap_or_default();
    let (store, database_path, config, proxy, chat_id) = {
        let guard = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        let chat_id = configured_chat_id(&guard).ok_or_else(|| {
            "尚未配置目标 Telegram Chat ID，请先在 Telegram 页面完成配置。".to_owned()
        })?;
        let store = guard
            .telegram_secrets
            .clone()
            .ok_or_else(|| "未检测到 Telegram 凭据存储服务。".to_owned())?;
        (
            store,
            guard.executor.database_path().to_owned(),
            guard.config.telegram.clone(),
            guard.telegram_proxy()?,
            chat_id,
        )
    };

    tauri::async_runtime::spawn_blocking(move || {
        let database = Database::open(database_path).map_err(|error| error.to_string())?;
        let (_, _, secret_ref) = database
            .active_telegram_credential_generation()
            .map_err(|error| error.to_string())?
            .ok_or_else(|| "尚未配置已验证的 Telegram Bot Token。".to_owned())?;
        let raw_token = store
            .get(&secret_ref)
            .map_err(|_| "无法从系统凭据库读取 Telegram Bot Token。".to_owned())?
            .ok_or_else(|| "Telegram Bot Token 已丢失，请重新验证凭据。".to_owned())?;
        let token = BotToken::new(raw_token)
            .map_err(|_| "已保存的 Telegram Bot Token 格式无效。".to_owned())?;
        let transport = ReqwestTelegramTransport::with_api_endpoint(
            config.endpoint()?,
            Duration::from_secs(config.connect_timeout_seconds.max(10)),
            proxy,
        )
        .map_err(|error| error.to_string())?;
        execute_telegram_tag_sync(
            &database,
            &transport,
            &token,
            &chat_id,
            &request,
            &now_iso(),
            Duration::from_millis(DEFAULT_EDIT_PACE_MS),
        )
    })
    .await
    .map_err(|error| format!("补标签任务执行异常：{error}"))?
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::VecDeque;

    use xarchive_core::{ArchiveAuthor, ArchiveMetadata};
    use xarchive_storage::{Database, NewTgDelivery};
    use xarchive_telegram::{
        BotToken, TelegramError, TelegramRequest, TelegramResponse, TelegramTransport,
    };

    use super::*;

    struct FakeTransport {
        responses: RefCell<VecDeque<Result<TelegramResponse, TelegramError>>>,
        sent: RefCell<Vec<TelegramRequest>>,
    }

    impl FakeTransport {
        fn new(responses: Vec<Result<TelegramResponse, TelegramError>>) -> Self {
            Self {
                responses: RefCell::new(responses.into()),
                sent: RefCell::new(Vec::new()),
            }
        }
    }

    impl TelegramTransport for FakeTransport {
        fn send(
            &self,
            _token: &BotToken,
            request: TelegramRequest,
        ) -> Result<TelegramResponse, TelegramError> {
            self.sent.borrow_mut().push(request);
            self.responses.borrow_mut().pop_front().unwrap_or_else(|| {
                Ok(TelegramResponse {
                    ok: true,
                    result: Some(serde_json::json!({ "message_id": 1 })),
                    error_code: None,
                    description: None,
                    parameters: None,
                })
            })
        }
    }

    fn seed_delivered_tweet(
        db: &Database,
        tweet_id: &str,
        username: &str,
        message_id: i64,
        upload_mode: &str,
    ) {
        let user_row_id = db
            .upsert_user(
                &format!("u-{username}"),
                Some(username),
                Some(&username.to_uppercase()),
                "2026-12-10T08:00:00Z",
            )
            .unwrap();
        let row_id = db
            .insert_tweet(
                tweet_id,
                &format!("https://x.com/{username}/status/{tweet_id}"),
                "post",
                &format!("Hello from {username}"),
                "2026-12-10T08:00:00Z",
            )
            .unwrap();
        db.set_tweet_user(row_id, user_row_id).unwrap();
        let metadata = ArchiveMetadata {
            schema_version: 2,
            tweet_id: tweet_id.to_owned(),
            url: format!("https://x.com/{username}/status/{tweet_id}"),
            author: ArchiveAuthor {
                user_id: Some(format!("u-{username}")),
                username: Some(username.to_owned()),
                display_name: Some(username.to_uppercase()),
            },
            text: format!("Hello from {username}"),
            tweet_type: "post".into(),
            created_at: Some("1796891297561".into()),
            media: Vec::new(),
            archived_at: "2026-12-10T08:30:00Z".into(),
            reply_to: None,
            quoted_tweet: None,
        };
        db.update_tweet_metadata(row_id, &metadata, &format!("{username}/{tweet_id}"))
            .unwrap();
        db.record_tg_delivery(&NewTgDelivery {
            tweet_id: tweet_id.to_owned(),
            media_asset_id: None,
            chat_id: "-100123456".into(),
            message_id,
            media_group_id: None,
            group_chunk_index: 0,
            is_caption_carrier: true,
            upload_mode: upload_mode.to_owned(),
            file_unique_id: None,
            caption_template_ver: Some("v0.5.0-created_at".into()),
            delivery_state: "active".into(),
            source: "bot_push".into(),
            sent_at: "2026-12-10T08:35:00Z".into(),
            last_verified_at: Some("2026-12-10T08:35:00Z".into()),
        })
        .unwrap();
    }

    #[test]
    fn sync_edits_photo_and_text_with_author_tags_and_skips_second_run() {
        let db = Database::open_in_memory().unwrap();
        seed_delivered_tweet(&db, "1001", "NASA", 501, "photo");
        seed_delivered_tweet(&db, "1002", "ESA", 502, "text");
        db.add_auto_tag_rule("username", "@NASA", "航天", "2026-12-10T09:00:00Z")
            .unwrap();
        db.add_auto_tag_rule("username", "esa", "欧洲航天", "2026-12-10T09:00:00Z")
            .unwrap();

        let transport = FakeTransport::new(vec![]);
        let token = BotToken::new("123456:ABCDEF_valid_token").unwrap();
        let req = TelegramTagSyncRequest::default();

        let first = execute_telegram_tag_sync(
            &db,
            &transport,
            &token,
            "-100123456",
            &req,
            "2026-12-10T09:05:00Z",
            Duration::ZERO,
        )
        .unwrap();
        assert_eq!(first.rules_attached, 2);
        assert_eq!(first.updated, 2);
        assert_eq!(first.skipped_already_synced, 0);

        let sent = transport.sent.borrow();
        assert_eq!(sent.len(), 2);
        match &sent[0] {
            TelegramRequest::EditMessageCaption(edit) => {
                assert_eq!(edit.message_id, 501);
                assert!(edit.caption.contains("#航天"));
                assert!(edit.caption.contains("发布时间：2026-12-10 08:28 UTC"));
            }
            other => panic!("expected EditMessageCaption, got {other:?}"),
        }
        match &sent[1] {
            TelegramRequest::EditMessageText(edit) => {
                assert_eq!(edit.message_id, 502);
                assert!(edit.text.contains("#欧洲航天"));
            }
            other => panic!("expected EditMessageText, got {other:?}"),
        }
        drop(sent);

        // Second run must skip both messages via caption fingerprint.
        let transport2 = FakeTransport::new(vec![]);
        let second = execute_telegram_tag_sync(
            &db,
            &transport2,
            &token,
            "-100123456",
            &req,
            "2026-12-10T09:10:00Z",
            Duration::ZERO,
        )
        .unwrap();
        assert_eq!(second.updated, 0);
        assert_eq!(second.skipped_already_synced, 2);
        assert!(transport2.sent.borrow().is_empty());
    }

    #[test]
    fn sync_handles_not_modified_and_429_rate_limit_cleanly() {
        let db = Database::open_in_memory().unwrap();
        seed_delivered_tweet(&db, "2001", "NASA", 601, "photo");
        seed_delivered_tweet(&db, "2002", "NASA", 602, "photo");
        db.add_auto_tag_rule("username", "nasa", "NASA", "2026-12-10T09:00:00Z")
            .unwrap();

        let transport = FakeTransport::new(vec![
            Err(TelegramError::Api {
                code: 400,
                description: "Bad Request: message is not modified".into(),
                parameters: None,
            }),
            Err(TelegramError::Api {
                code: 429,
                description: "Too Many Requests: retry after 60".into(),
                parameters: Some(serde_json::json!({ "retry_after": 60 })),
            }),
        ]);
        let token = BotToken::new("123456:ABCDEF_valid_token").unwrap();
        let report = execute_telegram_tag_sync(
            &db,
            &transport,
            &token,
            "-100123456",
            &TelegramTagSyncRequest::default(),
            "2026-12-10T09:05:00Z",
            Duration::ZERO,
        )
        .unwrap();
        assert_eq!(report.unchanged, 1);
        assert!(report.rate_limited);
        assert_eq!(report.retry_after_seconds, Some(60));
    }
}
