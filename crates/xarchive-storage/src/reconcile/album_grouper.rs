//! Album and multi-chunk grouping for remote Telegram channel messages.
//!
//! Priority order:
//! 1. Exact ledger anchor: `(chat_id, message_id)` already recorded in
//!    `tg_deliveries` inherits its known `tweet_id` and `media_group_id`.
//! 2. Native `grouped_id`: populated by future MTProto providers.
//! 3. Heuristic grouping (Desktop `result.json`):
//!    - Carrier media message with `extracted_tweet_ids` opens a group.
//!    - Standalone text metadata message (`!has_media`) with
//!      `extracted_tweet_ids` anchors immediately following empty-caption
//!      media (handling long-caption tweets and v0.4.x `plan_version 1/2`).
//!    - Consecutive empty-caption media messages from the same sender within
//!      the time window (`<= 2s` from previous or `<= 5s` from carrier) join
//!      the group up to Telegram's 10-item album limit.
//!    - When a 10-item tweet group is immediately followed (within `<= 5s`,
//!      same sender) by another empty-caption media message, a continuation
//!      chunk (`chunk_index + 1`) is opened with the same `tweet_id`, matching
//!      `intent_planning.rs` where only `media[0]` carries the merged caption.

use std::collections::{BTreeMap, HashMap};

use xarchive_core::RemoteChannelMessage;
use xarchive_telegram::TELEGRAM_MEDIA_GROUP_LIMIT;

const ADJACENT_DELTA_SECS: i64 = 2;
const CARRIER_DELTA_SECS: i64 = 5;
const CONTINUATION_DELTA_SECS: i64 = 5;
const TEXT_ANCHOR_DELTA_SECS: i64 = 5;

/// Known delivery metadata from `tg_deliveries` used for Priority-1 anchoring.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownDeliveryAnchor {
    pub tweet_id: String,
    pub media_group_id: Option<String>,
    pub group_chunk_index: i64,
}

/// How a `RemoteMediaGroup` was formed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupOrigin {
    ExactLedger,
    NativeGroupedId,
    Heuristic,
}

/// Logical media group (single media or album chunk) resolved from remote
/// channel messages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteMediaGroup {
    pub tweet_id: Option<String>,
    pub group_key: Option<String>,
    pub chunk_index: i64,
    pub origin: GroupOrigin,
    pub messages: Vec<RemoteChannelMessage>,
}

struct PendingHeuristicGroup {
    tweet_id: Option<String>,
    chunk_index: i64,
    carrier_date_unix: i64,
    last_date_unix: i64,
    sender_id: Option<String>,
    messages: Vec<RemoteChannelMessage>,
}

struct PendingTextAnchor {
    tweet_id: String,
    date_unix: i64,
    sender_id: Option<String>,
}

/// Group remote channel messages into logical media groups.
pub fn group_remote_messages(
    messages: &[RemoteChannelMessage],
    known_deliveries: &HashMap<i64, KnownDeliveryAnchor>,
) -> Vec<RemoteMediaGroup> {
    let mut sorted: Vec<RemoteChannelMessage> = messages.to_vec();
    sorted.sort_by_key(|m| m.message_id);

    // Priority 1: collect messages already anchored in `tg_deliveries`.
    let mut exact_groups: BTreeMap<(i64, String, Option<String>), RemoteMediaGroup> =
        BTreeMap::new();
    // Priority 2: collect messages carrying a native `grouped_id`.
    let mut native_groups: BTreeMap<(i64, String), RemoteMediaGroup> = BTreeMap::new();
    let mut native_first_id: HashMap<String, i64> = HashMap::new();
    let mut exact_first_id: HashMap<(String, Option<String>), i64> = HashMap::new();

    let mut remaining = Vec::new();

    for msg in sorted {
        if let Some(anchor) = known_deliveries.get(&msg.message_id) {
            if !msg.has_media {
                continue;
            }
            let key_pair = (anchor.tweet_id.clone(), anchor.media_group_id.clone());
            let first_id = *exact_first_id
                .entry(key_pair.clone())
                .or_insert(msg.message_id);
            let map_key = (first_id, key_pair.0, key_pair.1);
            let entry = exact_groups
                .entry(map_key)
                .or_insert_with(|| RemoteMediaGroup {
                    tweet_id: Some(anchor.tweet_id.clone()),
                    group_key: anchor.media_group_id.clone(),
                    chunk_index: anchor.group_chunk_index,
                    origin: GroupOrigin::ExactLedger,
                    messages: Vec::new(),
                });
            entry.messages.push(msg);
            continue;
        }

        if msg.has_media
            && let Some(gid) = msg.grouped_id.as_deref().filter(|s| !s.is_empty())
        {
            let first_id = *native_first_id
                .entry(gid.to_owned())
                .or_insert(msg.message_id);
            let map_key = (first_id, gid.to_owned());
            let entry = native_groups
                .entry(map_key)
                .or_insert_with(|| RemoteMediaGroup {
                    tweet_id: msg.extracted_tweet_ids.first().cloned(),
                    group_key: Some(gid.to_owned()),
                    chunk_index: 0,
                    origin: GroupOrigin::NativeGroupedId,
                    messages: Vec::new(),
                });
            if entry.tweet_id.is_none() {
                entry.tweet_id = msg.extracted_tweet_ids.first().cloned();
            }
            entry.messages.push(msg);
            continue;
        }

        remaining.push(msg);
    }

    // Priority 3: heuristic grouping on remaining messages.
    let heuristic_groups = run_heuristic_grouping(remaining);

    let mut all_groups =
        Vec::with_capacity(exact_groups.len() + native_groups.len() + heuristic_groups.len());
    all_groups.extend(exact_groups.into_values());
    all_groups.extend(native_groups.into_values());
    all_groups.extend(heuristic_groups);
    all_groups.sort_by_key(|g| g.messages.first().map_or(i64::MAX, |m| m.message_id));
    all_groups
}

fn run_heuristic_grouping(messages: Vec<RemoteChannelMessage>) -> Vec<RemoteMediaGroup> {
    let mut out = Vec::new();
    let mut active: Option<PendingHeuristicGroup> = None;
    let mut text_anchor: Option<PendingTextAnchor> = None;

    for msg in messages {
        if !msg.has_media {
            flush_pending(&mut active, &mut out);
            if let Some(tweet_id) = msg.extracted_tweet_ids.first() {
                text_anchor = Some(PendingTextAnchor {
                    tweet_id: tweet_id.clone(),
                    date_unix: msg.date_unix,
                    sender_id: msg.sender_id.clone(),
                });
            } else {
                text_anchor = None;
            }
            continue;
        }

        // Case 1: media message carries an explicit tweet_id -> new carrier group.
        if let Some(tweet_id) = msg.extracted_tweet_ids.first() {
            flush_pending(&mut active, &mut out);
            text_anchor = None;
            active = Some(PendingHeuristicGroup {
                tweet_id: Some(tweet_id.clone()),
                chunk_index: 0,
                carrier_date_unix: msg.date_unix,
                last_date_unix: msg.date_unix,
                sender_id: msg.sender_id.clone(),
                messages: vec![msg],
            });
            continue;
        }

        // Case 2: media message with non-empty caption but no tweet_id -> standalone orphan.
        if !msg.is_empty_caption {
            flush_pending(&mut active, &mut out);
            text_anchor = None;
            active = Some(PendingHeuristicGroup {
                tweet_id: None,
                chunk_index: 0,
                carrier_date_unix: msg.date_unix,
                last_date_unix: msg.date_unix,
                sender_id: msg.sender_id.clone(),
                messages: vec![msg],
            });
            continue;
        }

        // Case 3: empty-caption media message without independent tweet_id.
        if let Some(group) = active.as_mut() {
            let sender_ok =
                senders_compatible(group.sender_id.as_deref(), msg.sender_id.as_deref());
            let within_chunk_window = (msg.date_unix - group.last_date_unix).abs()
                <= ADJACENT_DELTA_SECS
                || (msg.date_unix - group.carrier_date_unix).abs() <= CARRIER_DELTA_SECS;

            if sender_ok && group.messages.len() < TELEGRAM_MEDIA_GROUP_LIMIT && within_chunk_window
            {
                group.last_date_unix = msg.date_unix;
                group.messages.push(msg);
                continue;
            }

            // Continuation chunk (>10 media split): second chunk has empty caption.
            let within_continuation =
                (msg.date_unix - group.last_date_unix).abs() <= CONTINUATION_DELTA_SECS;
            if sender_ok
                && group.messages.len() == TELEGRAM_MEDIA_GROUP_LIMIT
                && group.tweet_id.is_some()
                && within_continuation
            {
                let next_tweet_id = group.tweet_id.clone();
                let next_chunk_index = group.chunk_index + 1;
                let next_sender = group.sender_id.clone().or_else(|| msg.sender_id.clone());
                flush_pending(&mut active, &mut out);
                active = Some(PendingHeuristicGroup {
                    tweet_id: next_tweet_id,
                    chunk_index: next_chunk_index,
                    carrier_date_unix: msg.date_unix,
                    last_date_unix: msg.date_unix,
                    sender_id: next_sender,
                    messages: vec![msg],
                });
                continue;
            }
        }

        // Check if a preceding standalone metadata text message anchors this media.
        if let Some(anchor) = text_anchor.as_ref() {
            let sender_ok =
                senders_compatible(anchor.sender_id.as_deref(), msg.sender_id.as_deref());
            let within_text_window =
                (msg.date_unix - anchor.date_unix).abs() <= TEXT_ANCHOR_DELTA_SECS;
            if sender_ok && within_text_window {
                let anchored_tweet_id = anchor.tweet_id.clone();
                text_anchor = None;
                flush_pending(&mut active, &mut out);
                active = Some(PendingHeuristicGroup {
                    tweet_id: Some(anchored_tweet_id),
                    chunk_index: 0,
                    carrier_date_unix: msg.date_unix,
                    last_date_unix: msg.date_unix,
                    sender_id: msg.sender_id.clone(),
                    messages: vec![msg],
                });
                continue;
            }
        }

        // Otherwise start a new unanchored orphan group.
        flush_pending(&mut active, &mut out);
        text_anchor = None;
        active = Some(PendingHeuristicGroup {
            tweet_id: None,
            chunk_index: 0,
            carrier_date_unix: msg.date_unix,
            last_date_unix: msg.date_unix,
            sender_id: msg.sender_id.clone(),
            messages: vec![msg],
        });
    }

    flush_pending(&mut active, &mut out);
    out
}

fn flush_pending(pending: &mut Option<PendingHeuristicGroup>, out: &mut Vec<RemoteMediaGroup>) {
    if let Some(group) = pending.take()
        && !group.messages.is_empty()
    {
        out.push(RemoteMediaGroup {
            tweet_id: group.tweet_id,
            group_key: None,
            chunk_index: group.chunk_index,
            origin: GroupOrigin::Heuristic,
            messages: group.messages,
        });
    }
}

fn senders_compatible(left: Option<&str>, right: Option<&str>) -> bool {
    match (left, right) {
        (Some(a), Some(b)) => a == b,
        _ => true,
    }
}
