//! Bridge between Telegram outbox execution and the v0.5.0 `tg_deliveries` /
//! `media_assets` ledger:
//!
//! 1. **Pre-send idempotency filter**: skips media items whose `media_asset_id`
//!    already has `delivery_state = 'active'` for `(tweet_id, chat_id)`, and
//!    short-circuits the outbox entry when every item in the batch is already
//!    delivered.
//! 2. **Post-send unpacking**: unpacks `Message` / `Message[]` results from
//!    `SendAttemptSuccess::results_json` into `tg_deliveries` rows with exact
//!    `group_chunk_index`, `is_caption_carrier`, `media_group_id`,
//!    `file_unique_id`, and `caption_template_ver`.

use std::collections::HashMap;
use std::path::Path;

use xarchive_storage::{
    DELIVERY_SOURCE_BOT_PUSH, DELIVERY_STATE_ACTIVE, Database, LOCAL_STATE_PRESENT, NewTgDelivery,
    UpsertMediaAsset,
};
use xarchive_telegram::{
    CAPTION_TEMPLATE_VERSION, MediaKind, OutboxEntry, PlannedMediaItem, SendAttemptSuccess,
    SendPayload, TelegramDeliveredMessage,
};

#[derive(Debug, Clone)]
pub(in crate::telegram_send) enum IdempotentPayloadAction {
    /// Every media item in this unit already has an `active` delivery in
    /// `tg_deliveries`; short-circuit without making any network call.
    AlreadyDelivered { existing_message_id: String },
    /// Proceed with sending this (possibly narrowed) payload.
    Send {
        payload: Option<SendPayload>,
        /// For media payloads, the `media_assets.id` (when known) parallel to
        /// `SendPayload::Media.items`.
        matched_asset_ids: Vec<Option<i64>>,
        /// 0-based album/media chunk index for this outbox unit.
        group_chunk_index: i64,
    },
}

fn normalize_posix_rel(path: &Path) -> String {
    path.to_string_lossy()
        .replace('\\', "/")
        .trim_start_matches("./")
        .trim_start_matches('/')
        .to_owned()
}

/// Extract 0-based media chunk index from an outbox entry's idempotency key.
///
/// `plan_media_sends` suffixes each unit with its starting item offset
/// (`tweet-1:media:0`, `tweet-1:media:10`, `tweet-1:media:20`, ...), so we
/// divide by `TELEGRAM_MEDIA_GROUP_LIMIT` (10) to obtain the 0-based chunk
/// index (`0`, `1`, `2`, ...).
pub(in crate::telegram_send) fn derive_group_chunk_index(entry: &OutboxEntry) -> i64 {
    if let Some((_, tail)) = entry.idempotency_key.rsplit_once(":media:")
        && let Ok(parsed) = tail.parse::<i64>()
    {
        let limit = xarchive_telegram::TELEGRAM_MEDIA_GROUP_LIMIT as i64;
        return (parsed.max(0)) / limit;
    }
    entry.plan_order.max(0)
}

fn media_kind_to_asset_type(kind: MediaKind, mime: Option<&str>) -> &'static str {
    if mime.is_some_and(|m| m.eq_ignore_ascii_case("image/gif")) {
        return "gif";
    }
    match kind {
        MediaKind::Photo => "photo",
        MediaKind::Video => "video",
        MediaKind::Document => "photo",
    }
}

/// Filter a resolved payload against `tg_deliveries` (`delivery_state = 'active'`)
/// before transmitting over the network.
pub(in crate::telegram_send) fn prepare_idempotent_payload(
    database: &Database,
    entry: &OutboxEntry,
    raw_relative_payload: Option<&SendPayload>,
    resolved_payload: Option<SendPayload>,
) -> IdempotentPayloadAction {
    let group_chunk_index = derive_group_chunk_index(entry);
    let Some(tweet_row_id) = entry.tweet_id else {
        return IdempotentPayloadAction::Send {
            payload: resolved_payload,
            matched_asset_ids: Vec::new(),
            group_chunk_index,
        };
    };
    let Ok(Some(tweet_id)) = database.tweet_string_id_by_row_id(tweet_row_id) else {
        return IdempotentPayloadAction::Send {
            payload: resolved_payload,
            matched_asset_ids: Vec::new(),
            group_chunk_index,
        };
    };

    let Some(SendPayload::Media {
        chat_id,
        message_thread_id,
        items,
    }) = resolved_payload
    else {
        return IdempotentPayloadAction::Send {
            payload: resolved_payload,
            matched_asset_ids: Vec::new(),
            group_chunk_index,
        };
    };

    let assets = database
        .list_media_assets_for_tweet(&tweet_id)
        .unwrap_or_default();
    let active_asset_ids = database
        .list_active_delivered_media_asset_ids(&tweet_id, &chat_id)
        .unwrap_or_default();

    let rel_items: Option<&[PlannedMediaItem]> = match raw_relative_payload {
        Some(SendPayload::Media { items, .. }) => Some(items.as_slice()),
        _ => None,
    };

    let mut by_rel_path: HashMap<String, i64> = HashMap::new();
    for asset in &assets {
        if let Some(rel) = asset.local_rel_path.as_deref() {
            by_rel_path.insert(rel.to_owned(), asset.id);
        }
    }

    let original_first_caption = items.first().and_then(|item| item.caption.clone());
    let mut filtered_items = Vec::with_capacity(items.len());
    let mut matched_asset_ids = Vec::with_capacity(items.len());
    let mut skipped_count = 0usize;
    let mut first_item_skipped = false;

    for (idx, item) in items.into_iter().enumerate() {
        let rel_key = rel_items
            .and_then(|slice| slice.get(idx))
            .map(|raw| normalize_posix_rel(&raw.file_path))
            .unwrap_or_else(|| normalize_posix_rel(&item.file_path));

        let asset_id = by_rel_path.get(&rel_key).copied().or_else(|| {
            assets
                .iter()
                .find(|a| {
                    a.local_rel_path
                        .as_deref()
                        .is_some_and(|p| p.ends_with(&item.file_name))
                })
                .map(|a| a.id)
        });

        if let Some(aid) = asset_id
            && active_asset_ids.contains(&aid)
        {
            if idx == 0 {
                first_item_skipped = true;
            }
            skipped_count += 1;
            continue;
        }
        filtered_items.push(item);
        matched_asset_ids.push(asset_id);
    }

    // When item 0 (the original caption carrier) was already delivered and
    // skipped, carry its caption onto the first remaining media item so
    // partial-album re-uploads (including single-asset sends) preserve tweet
    // link/caption context.
    if first_item_skipped
        && let Some(first) = filtered_items.first_mut()
        && first.caption.is_none()
    {
        first.caption = original_first_caption;
    }

    if filtered_items.is_empty() && skipped_count > 0 {
        let existing_message_id = database
            .list_tg_deliveries_for_tweet(&tweet_id, Some(&chat_id))
            .ok()
            .and_then(|rows| {
                rows.into_iter()
                    .find(|row| row.delivery_state == DELIVERY_STATE_ACTIVE)
                    .map(|row| row.message_id.to_string())
            })
            .unwrap_or_else(|| "0".to_owned());
        return IdempotentPayloadAction::AlreadyDelivered {
            existing_message_id,
        };
    }

    IdempotentPayloadAction::Send {
        payload: Some(SendPayload::Media {
            chat_id,
            message_thread_id,
            items: filtered_items,
        }),
        matched_asset_ids,
        group_chunk_index,
    }
}

/// Unpack a confirmed Bot API response (`Message` or `Message[]`) and record
/// each delivered message into `tg_deliveries`.
#[allow(clippy::too_many_arguments)]
pub(in crate::telegram_send) fn record_confirmed_tg_deliveries(
    database: &Database,
    entry: &OutboxEntry,
    raw_relative_payload: Option<&SendPayload>,
    sent_payload: &SendPayload,
    matched_asset_ids: &[Option<i64>],
    group_chunk_index: i64,
    success: &SendAttemptSuccess,
    confirmed_at: &str,
) -> Result<usize, String> {
    let Some(tweet_row_id) = entry.tweet_id else {
        return Ok(0);
    };
    let Some(tweet_id) = database
        .tweet_string_id_by_row_id(tweet_row_id)
        .map_err(|error| error.to_string())?
    else {
        return Ok(0);
    };

    let unpacked = parse_delivered_messages(success);
    match sent_payload {
        SendPayload::Message { chat_id, .. } => {
            let msg_id = unpacked
                .first()
                .map(|m| m.message_id)
                .or_else(|| success.telegram_message_id.parse::<i64>().ok());
            let Some(message_id) = msg_id else {
                return Ok(0);
            };
            let delivery = NewTgDelivery {
                tweet_id,
                media_asset_id: None,
                chat_id: chat_id.clone(),
                message_id,
                media_group_id: None,
                group_chunk_index: 0,
                is_caption_carrier: true,
                upload_mode: "text".to_owned(),
                file_unique_id: None,
                caption_template_ver: Some(CAPTION_TEMPLATE_VERSION.to_owned()),
                delivery_state: DELIVERY_STATE_ACTIVE.to_owned(),
                source: DELIVERY_SOURCE_BOT_PUSH.to_owned(),
                sent_at: confirmed_at.to_owned(),
                last_verified_at: Some(confirmed_at.to_owned()),
            };
            let inserted = database
                .record_tg_delivery(&delivery)
                .map_err(|error| error.to_string())?
                .is_some();
            Ok(usize::from(inserted))
        }
        SendPayload::Media { chat_id, items, .. } => {
            let rel_items: Option<&[PlannedMediaItem]> = match raw_relative_payload {
                Some(SendPayload::Media { items, .. }) => Some(items.as_slice()),
                _ => None,
            };
            let base_index =
                group_chunk_index * (xarchive_telegram::TELEGRAM_MEDIA_GROUP_LIMIT as i64);
            let mut deliveries = Vec::with_capacity(items.len());

            for (pos, item) in items.iter().enumerate() {
                let msg = unpacked.get(pos);
                let message_id = msg.map(|m| m.message_id).or_else(|| {
                    if pos == 0 {
                        success.telegram_message_id.parse::<i64>().ok()
                    } else {
                        None
                    }
                });
                let Some(message_id) = message_id else {
                    continue;
                };

                // Ensure we have a `media_assets` row ID for this media item.
                let asset_id = match matched_asset_ids.get(pos).copied().flatten() {
                    Some(id) => Some(id),
                    None => {
                        let rel_path = rel_items
                            .and_then(|slice| slice.get(pos))
                            .map(|raw| normalize_posix_rel(&raw.file_path))
                            .unwrap_or_else(|| normalize_posix_rel(&item.file_path));
                        let media_index = base_index + (pos as i64) + 1;
                        let upsert = UpsertMediaAsset {
                            tweet_id: tweet_id.clone(),
                            media_index,
                            media_type: media_kind_to_asset_type(
                                item.media_kind,
                                item.mime_type.as_deref(),
                            )
                            .to_owned(),
                            source_url: None,
                            local_rel_path: Some(rel_path),
                            file_size: item.size_bytes.map(|v| v as i64),
                            sha256: item.content_sha256.clone(),
                            width: None,
                            height: None,
                            duration_ms: None,
                            local_state: LOCAL_STATE_PRESENT.to_owned(),
                            now: confirmed_at.to_owned(),
                        };
                        database.upsert_media_asset(&upsert).ok()
                    }
                };

                let upload_mode = msg
                    .map(|m| m.upload_mode.clone())
                    .unwrap_or_else(|| match item.media_kind {
                        MediaKind::Photo => "photo".to_owned(),
                        MediaKind::Video => "video".to_owned(),
                        MediaKind::Document => "document".to_owned(),
                    });
                let is_caption_carrier = pos == 0
                    && item
                        .caption
                        .as_deref()
                        .is_some_and(|c| !c.trim().is_empty());

                deliveries.push(NewTgDelivery {
                    tweet_id: tweet_id.clone(),
                    media_asset_id: asset_id,
                    chat_id: chat_id.clone(),
                    message_id,
                    media_group_id: msg.and_then(|m| m.media_group_id.clone()),
                    group_chunk_index,
                    is_caption_carrier,
                    upload_mode,
                    file_unique_id: msg.and_then(|m| m.file_unique_id.clone()),
                    caption_template_ver: Some(CAPTION_TEMPLATE_VERSION.to_owned()),
                    delivery_state: DELIVERY_STATE_ACTIVE.to_owned(),
                    source: DELIVERY_SOURCE_BOT_PUSH.to_owned(),
                    sent_at: confirmed_at.to_owned(),
                    last_verified_at: Some(confirmed_at.to_owned()),
                });
            }

            database
                .record_tg_deliveries_batch(&deliveries)
                .map_err(|error| error.to_string())
        }
    }
}

fn parse_delivered_messages(success: &SendAttemptSuccess) -> Vec<TelegramDeliveredMessage> {
    let Some(raw) = success.results_json.as_deref() else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(raw) else {
        return Vec::new();
    };
    if let Some(messages) = value.get("messages")
        && let Ok(parsed) =
            serde_json::from_value::<Vec<TelegramDeliveredMessage>>(messages.clone())
    {
        return parsed;
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use xarchive_telegram::{OutboxState, plan_media_sends};

    fn make_entry(tweet_row_id: i64, key: &str, plan_order: i64) -> OutboxEntry {
        OutboxEntry {
            id: 1,
            bot_identity: "telegram-bot:42".into(),
            target_scope: "-100123:none".into(),
            chat_id: "-100123".into(),
            message_thread_id: None,
            idempotency_key: key.into(),
            request_fingerprint: "fp".into(),
            message_kind: "media_album".into(),
            config_version: 1,
            plan_version: 3,
            plan_order,
            tweet_id: Some(tweet_row_id),
            media_reference: None,
            content_sha256: None,
            payload_schema_version: Some(1),
            payload_json: None,
            state: OutboxState::InFlight,
            attempt_count: 1,
            claim_token: Some("claim-1".into()),
            claim_expires_at: None,
            request_started: true,
            next_retry_at: None,
            telegram_message_id: None,
            results_json: None,
            last_error_code: None,
            last_error_message: None,
            unknown_reason: None,
            created_at: "2026-12-18T00:00:00Z".into(),
            updated_at: "2026-12-18T00:00:00Z".into(),
        }
    }

    #[test]
    fn twelve_media_album_splits_into_two_chunks_and_short_circuits_on_retry() {
        let db = Database::open_in_memory().unwrap();
        let tweet_row = db
            .insert_tweet(
                "50001",
                "https://x.com/alice/status/50001",
                "post",
                "12 photos",
                "2026-12-18T00:00:00Z",
            )
            .unwrap();

        let mut planned_items = Vec::new();
        for idx in 1..=12 {
            let rel = format!("Tweets/alice/50001/{idx:02}.jpg");
            db.upsert_media_asset(&UpsertMediaAsset {
                tweet_id: "50001".into(),
                media_index: idx,
                media_type: "photo".into(),
                source_url: None,
                local_rel_path: Some(rel.clone()),
                file_size: Some(1024),
                sha256: None,
                width: None,
                height: None,
                duration_ms: None,
                local_state: LOCAL_STATE_PRESENT.into(),
                now: "2026-12-18T00:00:00Z".into(),
            })
            .unwrap();
            planned_items.push(PlannedMediaItem {
                media_kind: MediaKind::Photo,
                file_path: PathBuf::from(rel),
                file_name: format!("{idx:02}.jpg"),
                mime_type: Some("image/jpeg".into()),
                caption: (idx == 1).then(|| "tweet caption".to_owned()),
                content_sha256: None,
                size_bytes: Some(1024),
            });
        }

        // plan_media_sends splits 12 items into 2 chunks: 10 + 2.
        let units = plan_media_sends("-100123", None, planned_items, "tweet-50001:media");
        assert_eq!(units.len(), 2);

        for (chunk_idx, unit) in units.iter().enumerate() {
            let entry = make_entry(tweet_row, &unit.idempotency_key, chunk_idx as i64);
            let action = prepare_idempotent_payload(
                &db,
                &entry,
                Some(&unit.payload),
                Some(unit.payload.clone()),
            );
            let IdempotentPayloadAction::Send {
                payload: Some(sent_payload),
                matched_asset_ids,
                group_chunk_index,
            } = action
            else {
                panic!("expected Send for chunk {chunk_idx}");
            };
            assert_eq!(group_chunk_index, chunk_idx as i64);

            let count = match &sent_payload {
                SendPayload::Media { items, .. } => items.len(),
                _ => panic!("expected Media"),
            };
            let base_msg_id = 8000 + (chunk_idx as i64) * 100;
            let delivered_msgs: Vec<TelegramDeliveredMessage> = (0..count)
                .map(|pos| TelegramDeliveredMessage {
                    message_id: base_msg_id + (pos as i64),
                    media_group_id: Some(format!("mg-chunk-{chunk_idx}")),
                    file_id: Some(format!("fid-{chunk_idx}-{pos}")),
                    file_unique_id: Some(format!("funiq-{chunk_idx}-{pos}")),
                    upload_mode: "photo".into(),
                })
                .collect();
            let success = SendAttemptSuccess {
                telegram_message_id: base_msg_id.to_string(),
                results_json: Some(serde_json::json!({ "messages": delivered_msgs }).to_string()),
            };
            let inserted = record_confirmed_tg_deliveries(
                &db,
                &entry,
                Some(&unit.payload),
                &sent_payload,
                &matched_asset_ids,
                group_chunk_index,
                &success,
                "2026-12-18T00:05:00Z",
            )
            .unwrap();
            assert_eq!(inserted, count);
        }

        // Verify all 12 deliveries persisted with accurate chunk_index & caption carrier.
        let rows = db
            .list_tg_deliveries_for_tweet("50001", Some("-100123"))
            .unwrap();
        assert_eq!(rows.len(), 12);
        assert_eq!(rows.iter().filter(|r| r.group_chunk_index == 0).count(), 10);
        assert_eq!(rows.iter().filter(|r| r.group_chunk_index == 1).count(), 2);
        assert_eq!(rows.iter().filter(|r| r.is_caption_carrier).count(), 1);
        assert!(rows[0].is_caption_carrier);
        assert_eq!(rows[0].media_group_id.as_deref(), Some("mg-chunk-0"));
        assert_eq!(rows[0].file_unique_id.as_deref(), Some("funiq-0-0"));
        assert_eq!(rows[10].media_group_id.as_deref(), Some("mg-chunk-1"));
        assert_eq!(rows[10].file_unique_id.as_deref(), Some("funiq-1-0"));
        assert_eq!(
            rows[0].caption_template_ver.as_deref(),
            Some(CAPTION_TEMPLATE_VERSION)
        );

        // Re-running prepare_idempotent_payload on chunk 0 must short-circuit as AlreadyDelivered!
        let retry_entry = make_entry(tweet_row, &units[0].idempotency_key, 0);
        let retry_action = prepare_idempotent_payload(
            &db,
            &retry_entry,
            Some(&units[0].payload),
            Some(units[0].payload.clone()),
        );
        assert!(matches!(
            retry_action,
            IdempotentPayloadAction::AlreadyDelivered { .. }
        ));
    }

    #[test]
    fn partial_album_single_missing_asset_narrows_to_one_item_and_carries_caption() {
        let db = Database::open_in_memory().unwrap();
        let tweet_row = db
            .insert_tweet(
                "50002",
                "https://x.com/alice/status/50002",
                "post",
                "4 photos",
                "2026-12-18T00:00:00Z",
            )
            .unwrap();
        let mut planned_items = Vec::new();
        for idx in 1..=4 {
            let rel = format!("Tweets/alice/50002/{idx:02}.jpg");
            let asset_id = db
                .upsert_media_asset(&UpsertMediaAsset {
                    tweet_id: "50002".into(),
                    media_index: idx,
                    media_type: "photo".into(),
                    source_url: None,
                    local_rel_path: Some(rel.clone()),
                    file_size: Some(1024),
                    sha256: None,
                    width: None,
                    height: None,
                    duration_ms: None,
                    local_state: LOCAL_STATE_PRESENT.into(),
                    now: "2026-12-18T00:00:00Z".into(),
                })
                .unwrap();
            if idx != 3 {
                db.record_tg_delivery(&NewTgDelivery {
                    tweet_id: "50002".into(),
                    media_asset_id: Some(asset_id),
                    chat_id: "-100123".into(),
                    message_id: 9000 + idx,
                    media_group_id: Some("mg-50002".into()),
                    group_chunk_index: 0,
                    is_caption_carrier: idx == 1,
                    upload_mode: "photo".into(),
                    file_unique_id: None,
                    caption_template_ver: None,
                    delivery_state: DELIVERY_STATE_ACTIVE.into(),
                    source: DELIVERY_SOURCE_BOT_PUSH.into(),
                    sent_at: "2026-12-18T00:00:00Z".into(),
                    last_verified_at: None,
                })
                .unwrap();
            }
            planned_items.push(PlannedMediaItem {
                media_kind: MediaKind::Photo,
                file_path: PathBuf::from(rel),
                file_name: format!("{idx:02}.jpg"),
                mime_type: Some("image/jpeg".into()),
                caption: (idx == 1).then(|| "https://x.com/i/status/50002".to_owned()),
                content_sha256: None,
                size_bytes: Some(1024),
            });
        }
        let units = plan_media_sends("-100123", None, planned_items, "tweet-50002:media");
        assert_eq!(units.len(), 1);
        let entry = make_entry(tweet_row, &units[0].idempotency_key, 0);
        let action = prepare_idempotent_payload(
            &db,
            &entry,
            Some(&units[0].payload),
            Some(units[0].payload.clone()),
        );
        let IdempotentPayloadAction::Send {
            payload: Some(SendPayload::Media { items, .. }),
            matched_asset_ids,
            ..
        } = action
        else {
            panic!("expected narrowed Send payload");
        };
        assert_eq!(items.len(), 1);
        assert_eq!(matched_asset_ids.len(), 1);
        assert_eq!(items[0].file_name, "03.jpg");
        assert_eq!(
            items[0].caption.as_deref(),
            Some("https://x.com/i/status/50002")
        );
    }
}
