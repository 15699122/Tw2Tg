//! Backfill alignment for unrecorded remote media groups and
//! `legacy_unverified_tg` tweets.
//!
//! Aligns remote channel messages (grouped by `album_grouper`) against local
//! `media_assets` for a known `tweet_id`:
//! 1. Document mode exact match: if a remote message has `file_name` or
//!    `file_size` that uniquely matches an unoccupied local `media_asset`, bind
//!    it directly.
//! 2. Positional alignment: remaining messages in `message_id` ASC order bind
//!    to remaining unoccupied `media_assets` in `media_index` ASC order.
//! 3. Excess remote messages beyond the local asset count are never force-bound
//!    to already-active assets; they are returned as duplicate candidates.

use std::collections::HashSet;
use std::path::Path;

use xarchive_core::RemoteChannelMessage;

use crate::database::ledger::{
    DELIVERY_SOURCE_RECONCILE_IMPORT, DELIVERY_STATE_ACTIVE, MediaAssetRecord, NewTgDelivery,
};
use crate::reconcile::album_grouper::{GroupOrigin, RemoteMediaGroup};

/// Result of aligning one remote media group against a tweet's local assets.
#[derive(Debug, Clone)]
pub struct GroupBackfillPlan {
    pub new_deliveries: Vec<NewTgDelivery>,
    pub excess_message_ids: Vec<i64>,
}

/// Align unrecorded messages in `group` against `local_assets`, mutating
/// `occupied_asset_ids` and `known_message_ids` as new bindings are created.
pub fn plan_group_backfill(
    chat_id: &str,
    tweet_id: &str,
    group: &RemoteMediaGroup,
    local_assets: &[MediaAssetRecord],
    occupied_asset_ids: &mut HashSet<i64>,
    known_message_ids: &mut HashSet<i64>,
    now: &str,
) -> GroupBackfillPlan {
    let mut new_deliveries = Vec::new();
    let mut excess_message_ids = Vec::new();

    let unrecorded: Vec<&RemoteChannelMessage> = group
        .messages
        .iter()
        .filter(|m| m.has_media && !known_message_ids.contains(&m.message_id))
        .collect();

    if unrecorded.is_empty() {
        return GroupBackfillPlan {
            new_deliveries,
            excess_message_ids,
        };
    }

    let carrier_msg_id = group
        .messages
        .first()
        .map(|m| m.message_id)
        .unwrap_or(unrecorded[0].message_id);

    let media_group_id = if let Some(key) = &group.group_key {
        Some(key.clone())
    } else if group.messages.len() > 1 {
        Some(format!("reconcile:{chat_id}:{carrier_msg_id}"))
    } else {
        None
    };

    // First pass: try exact Document `file_name` / `file_size` matching.
    let mut assigned_assets: Vec<Option<i64>> = vec![None; unrecorded.len()];
    let mut newly_claimed: HashSet<i64> = HashSet::new();

    for (idx, msg) in unrecorded.iter().enumerate() {
        if let Some(asset_id) =
            find_unique_document_match(msg, local_assets, occupied_asset_ids, &newly_claimed)
        {
            assigned_assets[idx] = Some(asset_id);
            newly_claimed.insert(asset_id);
        }
    }

    // Second pass: positional alignment for remaining unrecorded messages.
    let remaining_assets: Vec<i64> = local_assets
        .iter()
        .filter(|a| !occupied_asset_ids.contains(&a.id) && !newly_claimed.contains(&a.id))
        .map(|a| a.id)
        .collect();
    let mut next_asset_iter = remaining_assets.into_iter();

    for (idx, msg) in unrecorded.iter().enumerate() {
        let asset_id = if let Some(matched) = assigned_assets[idx] {
            Some(matched)
        } else {
            next_asset_iter.next()
        };

        let Some(asset_id) = asset_id else {
            // No unoccupied local media_asset left: treat as excess/duplicate.
            excess_message_ids.push(msg.message_id);
            continue;
        };

        occupied_asset_ids.insert(asset_id);
        known_message_ids.insert(msg.message_id);

        let is_caption_carrier =
            msg.message_id == carrier_msg_id && !msg.is_empty_caption && group.chunk_index == 0;
        let upload_mode = msg.media_kind.as_deref().unwrap_or("document").to_owned();
        let sent_at = format_unix_iso8601(msg.date_unix, now);

        new_deliveries.push(NewTgDelivery {
            tweet_id: tweet_id.to_owned(),
            media_asset_id: Some(asset_id),
            chat_id: chat_id.to_owned(),
            message_id: msg.message_id,
            media_group_id: media_group_id.clone(),
            group_chunk_index: group.chunk_index,
            is_caption_carrier: is_caption_carrier
                || (group.origin == GroupOrigin::Heuristic
                    && idx == 0
                    && !msg.extracted_tweet_ids.is_empty()),
            upload_mode,
            file_unique_id: None,
            caption_template_ver: None,
            delivery_state: DELIVERY_STATE_ACTIVE.to_owned(),
            source: DELIVERY_SOURCE_RECONCILE_IMPORT.to_owned(),
            sent_at,
            last_verified_at: Some(now.to_owned()),
        });
    }

    GroupBackfillPlan {
        new_deliveries,
        excess_message_ids,
    }
}

fn find_unique_document_match(
    msg: &RemoteChannelMessage,
    local_assets: &[MediaAssetRecord],
    occupied_asset_ids: &HashSet<i64>,
    newly_claimed: &HashSet<i64>,
) -> Option<i64> {
    let available: Vec<&MediaAssetRecord> = local_assets
        .iter()
        .filter(|a| !occupied_asset_ids.contains(&a.id) && !newly_claimed.contains(&a.id))
        .collect();
    if available.is_empty() {
        return None;
    }

    // 1. Try unique filename match (Document mode preserves or embeds filename).
    if let Some(remote_name) = msg
        .file_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let matches: Vec<i64> = available
            .iter()
            .filter(|asset| {
                asset
                    .local_rel_path
                    .as_deref()
                    .and_then(|p| Path::new(p).file_name().and_then(|n| n.to_str()))
                    .is_some_and(|local_name| local_name.eq_ignore_ascii_case(remote_name))
            })
            .map(|a| a.id)
            .collect();
        if matches.len() == 1 {
            return Some(matches[0]);
        }
    }

    // 2. Try unique file_size match (useful for Document uploads where size is exact).
    if msg.media_kind.as_deref() == Some("document")
        && let Some(remote_size) = msg.file_size.filter(|&s| s > 0)
    {
        let matches: Vec<i64> = available
            .iter()
            .filter(|asset| asset.file_size == Some(remote_size))
            .map(|a| a.id)
            .collect();
        if matches.len() == 1 {
            return Some(matches[0]);
        }
    }

    None
}

fn format_unix_iso8601(unix_secs: i64, fallback: &str) -> String {
    if unix_secs <= 0 {
        return fallback.to_owned();
    }
    let days = unix_secs.div_euclid(86_400);
    let secs_of_day = unix_secs.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = secs_of_day / 3_600;
    let minute = (secs_of_day % 3_600) / 60;
    let second = secs_of_day % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// Howard Hinnant's days-to-civil algorithm (days since 1970-01-01).
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (year, m, d)
}
