//! Bidirectional channel reconciliation engine (Tw2TG v0.5.0 Batch 2).
//!
//! Compares a provider-agnostic `RemoteChannelSnapshot` against local SQLite
//! state (`tweets`, `media_assets`, `tg_deliveries`), backfills historical
//! `legacy_unverified_tg` records, detects five issue classes (`missing`,
//! `partial_album`, `duplicate`, `orphan_remote`, `missing_local`), and
//! persists results atomically unless `options.dry_run` is set.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::Path;

use rusqlite::params;
use serde_json::json;
use xarchive_core::{
    ISSUE_TYPE_DUPLICATE, ISSUE_TYPE_MISSING, ISSUE_TYPE_MISSING_LOCAL, ISSUE_TYPE_ORPHAN_REMOTE,
    ISSUE_TYPE_PARTIAL_ALBUM, ReconcileError, ReconcileIssueItem, ReconcileOptions,
    ReconcileReport, RemoteChannelProvider, RemoteChannelSnapshot,
};

use crate::Database;
use crate::asset_scanner::{
    rebuild_media_assets, refresh_media_assets_local_state, resolve_asset_path,
};
use crate::database::ledger::{
    DELIVERY_STATE_ACTIVE, DELIVERY_STATE_DELETED_REMOTE, LOCAL_STATE_CORRUPTED,
    LOCAL_STATE_MISSING, MediaAssetRecord, NewReconcileIssue, NewReconcileRun, NewTgDelivery,
    RemoteSyncCursor, TgDeliveryRecord,
};
use crate::reconcile::album_grouper::{
    KnownDeliveryAnchor, RemoteMediaGroup, group_remote_messages,
};
use crate::reconcile::backfill::plan_group_backfill;
use crate::reconcile::desktop_json::parse_iso8601_to_unix;

#[derive(Debug, Clone)]
struct LocalTweetMeta {
    tweet_id: String,
    expected_media_count: i64,
    legacy_unverified_tg: bool,
    archived_at_unix: Option<i64>,
}

/// Load a snapshot from `provider` and reconcile it against `db`.
pub fn reconcile_channel(
    db: &Database,
    provider: &dyn RemoteChannelProvider,
    options: &ReconcileOptions,
    now: &str,
) -> Result<ReconcileReport, ReconcileError> {
    let snapshot = provider.load_snapshot()?;
    reconcile_snapshot(db, &snapshot, options, now)
}

/// Reconcile an already-loaded `RemoteChannelSnapshot` against `db`.
pub fn reconcile_snapshot(
    db: &Database,
    snapshot: &RemoteChannelSnapshot,
    options: &ReconcileOptions,
    now: &str,
) -> Result<ReconcileReport, ReconcileError> {
    let expected_chat_id = options.expected_chat_id.trim();
    if expected_chat_id.is_empty() {
        return Err(ReconcileError::InvalidInput(
            "expected_chat_id must not be empty".to_owned(),
        ));
    }
    if snapshot.channel_chat_id != expected_chat_id && !options.allow_chat_id_mismatch {
        return Err(ReconcileError::ChatIdMismatch {
            expected: expected_chat_id.to_owned(),
            actual: snapshot.channel_chat_id.clone(),
        });
    }

    let chat_id = if options.allow_chat_id_mismatch {
        snapshot.channel_chat_id.as_str()
    } else {
        expected_chat_id
    };

    // Optional local disk check before comparison.
    let mut missing_local_issues = Vec::new();
    if options.include_local_disk_check
        && let Some(archive_root) = options.archive_root.as_deref()
    {
        missing_local_issues =
            run_local_disk_check(db, archive_root, chat_id, options.dry_run, now)?;
    }

    // Load local state into memory.
    let local_tweets = load_local_tweets(db)?;
    let local_tweets_map: HashMap<String, LocalTweetMeta> = local_tweets
        .iter()
        .cloned()
        .map(|t| (t.tweet_id.clone(), t))
        .collect();

    let all_assets = db
        .list_all_media_assets()
        .map_err(|e| ReconcileError::Storage(e.to_string()))?;
    let mut assets_by_tweet: HashMap<String, Vec<MediaAssetRecord>> = HashMap::new();
    for asset in all_assets {
        assets_by_tweet
            .entry(asset.tweet_id.clone())
            .or_default()
            .push(asset);
    }

    let existing_deliveries = db
        .list_tg_deliveries_for_chat(chat_id)
        .map_err(|e| ReconcileError::Storage(e.to_string()))?;

    // Index remote messages by message_id.
    let remote_msg_ids: HashSet<i64> = snapshot.messages.iter().map(|m| m.message_id).collect();
    let max_remote_msg_id = snapshot.messages.iter().map(|m| m.message_id).max();

    // Step 1: Verify existing active `tg_deliveries`.
    let mut deliveries_to_touch: Vec<i64> = Vec::new();
    let mut deliveries_to_mark_deleted: Vec<i64> = Vec::new();
    let mut deleted_tweets: HashSet<String> = HashSet::new();

    // Active deliveries that survive Step 1.
    let mut surviving_active_deliveries: Vec<TgDeliveryRecord> = Vec::new();
    let mut known_delivery_anchors: HashMap<i64, KnownDeliveryAnchor> = HashMap::new();
    let mut known_message_ids: HashSet<i64> = HashSet::new();

    for delivery in &existing_deliveries {
        known_message_ids.insert(delivery.message_id);
        if delivery.delivery_state != DELIVERY_STATE_ACTIVE {
            continue;
        }
        if remote_msg_ids.contains(&delivery.message_id) {
            deliveries_to_touch.push(delivery.id);
            surviving_active_deliveries.push(delivery.clone());
            known_delivery_anchors.insert(
                delivery.message_id,
                KnownDeliveryAnchor {
                    tweet_id: delivery.tweet_id.clone(),
                    media_group_id: delivery.media_group_id.clone(),
                    group_chunk_index: delivery.group_chunk_index,
                },
            );
        } else {
            let sent_unix = parse_iso8601_to_unix(&delivery.sent_at);
            if options
                .scope
                .contains_message(delivery.message_id, sent_unix)
            {
                deliveries_to_mark_deleted.push(delivery.id);
                deleted_tweets.insert(delivery.tweet_id.clone());
            } else {
                // Outside Partial scope: preserve as active.
                surviving_active_deliveries.push(delivery.clone());
            }
        }
    }

    // Group remote messages using Priority 1 (exact ledger) -> Priority 2 (native) -> Priority 3 (heuristic).
    let remote_groups = group_remote_messages(&snapshot.messages, &known_delivery_anchors);

    // Track active asset bindings & message IDs per tweet.
    let mut active_assets_by_tweet: HashMap<String, HashSet<i64>> = HashMap::new();
    let mut active_msg_ids_by_tweet: HashMap<String, BTreeSet<i64>> = HashMap::new();
    for d in &surviving_active_deliveries {
        if let Some(asset_id) = d.media_asset_id {
            active_assets_by_tweet
                .entry(d.tweet_id.clone())
                .or_default()
                .insert(asset_id);
        }
        active_msg_ids_by_tweet
            .entry(d.tweet_id.clone())
            .or_default()
            .insert(d.message_id);
    }

    // Step 2: Backfill unrecorded remote media groups for known local tweets,
    // and collect orphan remote groups + excess/duplicate messages.
    let mut planned_backfill_deliveries: Vec<NewTgDelivery> = Vec::new();
    let mut excess_msgs_by_tweet: BTreeMap<String, Vec<i64>> = BTreeMap::new();
    let mut matched_tweets_in_snapshot: HashSet<String> = HashSet::new();
    let mut orphan_issues: Vec<ReconcileIssueItem> = Vec::new();

    for group in &remote_groups {
        let Some(tweet_id) = group.tweet_id.as_deref() else {
            orphan_issues.push(build_orphan_issue(chat_id, group));
            continue;
        };
        if !local_tweets_map.contains_key(tweet_id) {
            orphan_issues.push(build_orphan_issue(chat_id, group));
            continue;
        }

        matched_tweets_in_snapshot.insert(tweet_id.to_owned());

        let local_assets = assets_by_tweet
            .get(tweet_id)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let occupied = active_assets_by_tweet
            .entry(tweet_id.to_owned())
            .or_default();

        let plan = plan_group_backfill(
            chat_id,
            tweet_id,
            group,
            local_assets,
            occupied,
            &mut known_message_ids,
            now,
        );

        for new_d in plan.new_deliveries {
            active_msg_ids_by_tweet
                .entry(tweet_id.to_owned())
                .or_default()
                .insert(new_d.message_id);
            planned_backfill_deliveries.push(new_d);
        }
        if !plan.excess_message_ids.is_empty() {
            excess_msgs_by_tweet
                .entry(tweet_id.to_owned())
                .or_default()
                .extend(plan.excess_message_ids);
        }
    }

    // Determine which tweets have their `legacy_unverified_tg` cleared / `last_reconciled_at` updated.
    let mut tweets_to_mark_reconciled: Vec<(String, bool)> = Vec::new();
    let mut legacy_tweets_backfilled = 0usize;
    for tweet in &local_tweets {
        let matched = matched_tweets_in_snapshot.contains(&tweet.tweet_id);
        if options.scope.is_full() || matched {
            if tweet.legacy_unverified_tg {
                legacy_tweets_backfilled += 1;
            }
            tweets_to_mark_reconciled.push((tweet.tweet_id.clone(), tweet.legacy_unverified_tg));
        }
    }

    // Step 3: Compute missing, partial_album, and duplicate issues per tweet.
    let mut missing_issues = Vec::new();
    let mut partial_issues = Vec::new();
    let mut duplicate_issues = Vec::new();

    for tweet in &local_tweets {
        let local_assets = assets_by_tweet
            .get(&tweet.tweet_id)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let expected_count = tweet.expected_media_count.max(local_assets.len() as i64);
        if expected_count <= 0 {
            continue;
        }

        let active_assets = active_assets_by_tweet
            .get(&tweet.tweet_id)
            .cloned()
            .unwrap_or_default();
        let active_msg_ids: Vec<i64> = active_msg_ids_by_tweet
            .get(&tweet.tweet_id)
            .map(|s| s.iter().copied().collect())
            .unwrap_or_default();

        let missing_asset_ids: Vec<i64> = local_assets
            .iter()
            .filter(|a| !active_assets.contains(&a.id))
            .map(|a| a.id)
            .collect();

        let active_count = active_assets.len() as i64;
        let in_scope_for_missing = options.scope.is_full()
            || deleted_tweets.contains(&tweet.tweet_id)
            || options.scope.contains_timestamp(tweet.archived_at_unix);

        if active_count == 0 {
            if in_scope_for_missing {
                let reason = if deleted_tweets.contains(&tweet.tweet_id) {
                    "all_deleted_remote"
                } else {
                    "never_delivered"
                };
                missing_issues.push(ReconcileIssueItem {
                    id: None,
                    issue_type: ISSUE_TYPE_MISSING.to_owned(),
                    tweet_id: Some(tweet.tweet_id.clone()),
                    chat_id: chat_id.to_owned(),
                    payload: json!({
                        "expected_count": expected_count,
                        "missing_media_asset_ids": missing_asset_ids,
                        "reason": reason,
                    }),
                    resolution: None,
                });
            }
        } else if expected_count > 1 && active_count < expected_count {
            let touched = options.scope.is_full()
                || matched_tweets_in_snapshot.contains(&tweet.tweet_id)
                || deleted_tweets.contains(&tweet.tweet_id);
            if touched {
                partial_issues.push(ReconcileIssueItem {
                    id: None,
                    issue_type: ISSUE_TYPE_PARTIAL_ALBUM.to_owned(),
                    tweet_id: Some(tweet.tweet_id.clone()),
                    chat_id: chat_id.to_owned(),
                    payload: json!({
                        "expected_count": expected_count,
                        "active_count": active_count,
                        "missing_media_asset_ids": missing_asset_ids,
                        "present_message_ids": active_msg_ids,
                    }),
                    resolution: None,
                });
            }
        }

        if let Some(mut dup_ids) = excess_msgs_by_tweet.remove(&tweet.tweet_id) {
            dup_ids.sort_unstable();
            dup_ids.dedup();
            // Guarantee disjointness from keep_message_ids.
            let keep_set: HashSet<i64> = active_msg_ids.iter().copied().collect();
            dup_ids.retain(|id| !keep_set.contains(id));
            if !dup_ids.is_empty() {
                let remote_count = active_msg_ids.len() + dup_ids.len();
                duplicate_issues.push(ReconcileIssueItem {
                    id: None,
                    issue_type: ISSUE_TYPE_DUPLICATE.to_owned(),
                    tweet_id: Some(tweet.tweet_id.clone()),
                    chat_id: chat_id.to_owned(),
                    payload: json!({
                        "expected_count": expected_count,
                        "remote_count": remote_count,
                        "keep_message_ids": active_msg_ids,
                        "duplicate_message_ids": dup_ids,
                    }),
                    resolution: None,
                });
            }
        }
    }

    let missing_count = missing_issues.len();
    let partial_count = partial_issues.len();
    let duplicate_count = duplicate_issues.len();
    let orphan_count = orphan_issues.len();
    let missing_local_count = missing_local_issues.len();

    let mut all_issues = Vec::with_capacity(
        missing_count + partial_count + duplicate_count + orphan_count + missing_local_count,
    );
    all_issues.extend(missing_issues);
    all_issues.extend(partial_issues);
    all_issues.extend(duplicate_issues);
    all_issues.extend(orphan_issues);
    all_issues.extend(missing_local_issues);

    let deliveries_backfilled = planned_backfill_deliveries.len();
    let deliveries_marked_deleted = deliveries_to_mark_deleted.len();

    // Step 4: Persist atomically unless dry_run.
    let run_id = if options.dry_run {
        None
    } else {
        let id = persist_reconcile_outcome(
            db,
            chat_id,
            &snapshot.provider_type,
            &snapshot.source_label,
            &deliveries_to_touch,
            &deliveries_to_mark_deleted,
            &planned_backfill_deliveries,
            &tweets_to_mark_reconciled,
            &mut all_issues,
            missing_count,
            partial_count,
            duplicate_count,
            orphan_count,
            max_remote_msg_id,
            now,
        )?;
        Some(id)
    };

    Ok(ReconcileReport {
        run_id,
        chat_id: chat_id.to_owned(),
        provider_type: snapshot.provider_type.clone(),
        source_label: snapshot.source_label.clone(),
        dry_run: options.dry_run,
        scope: options.scope.clone(),
        remote_messages_scanned: snapshot.messages.len(),
        missing_count,
        partial_count,
        duplicate_count,
        orphan_count,
        missing_local_count,
        legacy_tweets_backfilled,
        deliveries_backfilled,
        deliveries_marked_deleted,
        created_at: now.to_owned(),
        issues: all_issues,
    })
}

fn build_orphan_issue(chat_id: &str, group: &RemoteMediaGroup) -> ReconcileIssueItem {
    let message_ids: Vec<i64> = group.messages.iter().map(|m| m.message_id).collect();
    let date_unix = group.messages.first().map_or(0, |m| m.date_unix);
    let caption_excerpt = group
        .messages
        .iter()
        .find_map(|m| m.caption_excerpt.clone());
    ReconcileIssueItem {
        id: None,
        issue_type: ISSUE_TYPE_ORPHAN_REMOTE.to_owned(),
        tweet_id: None,
        chat_id: chat_id.to_owned(),
        payload: json!({
            "message_ids": message_ids,
            "parsed_tweet_id": group.tweet_id,
            "date_unix": date_unix,
            "media_count": group.messages.len(),
            "caption_excerpt": caption_excerpt,
        }),
        resolution: None,
    }
}

fn run_local_disk_check(
    db: &Database,
    archive_root: &Path,
    chat_id: &str,
    dry_run: bool,
    now: &str,
) -> Result<Vec<ReconcileIssueItem>, ReconcileError> {
    if !dry_run {
        // Backfill missing media_assets rows for any legacy tweets first.
        let legacy_missing: i64 = db
            .connection
            .query_row(
                "SELECT COUNT(*) FROM media m
                 JOIN tweets t ON t.id = m.tweet_id
                 WHERE NOT EXISTS (
                     SELECT 1 FROM media_assets a
                     WHERE a.tweet_id = t.tweet_id AND a.media_index = m.media_index
                 )",
                [],
                |row| row.get(0),
            )
            .map_err(|e| ReconcileError::Storage(e.to_string()))?;
        if legacy_missing > 0 {
            rebuild_media_assets(db, archive_root, now)
                .map_err(|e| ReconcileError::Storage(e.to_string()))?;
        }
        refresh_media_assets_local_state(db, archive_root, now)
            .map_err(|e| ReconcileError::Storage(e.to_string()))?;
    }

    let assets = db
        .list_all_media_assets()
        .map_err(|e| ReconcileError::Storage(e.to_string()))?;
    let mut issues = Vec::new();
    for asset in assets {
        let effective_state = if dry_run {
            probe_asset_local_state(archive_root, asset.local_rel_path.as_deref())
        } else {
            asset.local_state.as_str()
        };
        if matches!(effective_state, LOCAL_STATE_MISSING | LOCAL_STATE_CORRUPTED) {
            issues.push(ReconcileIssueItem {
                id: None,
                issue_type: ISSUE_TYPE_MISSING_LOCAL.to_owned(),
                tweet_id: Some(asset.tweet_id.clone()),
                chat_id: chat_id.to_owned(),
                payload: json!({
                    "media_asset_id": asset.id,
                    "media_index": asset.media_index,
                    "local_rel_path": asset.local_rel_path,
                    "local_state": effective_state,
                }),
                resolution: None,
            });
        }
    }
    Ok(issues)
}

fn probe_asset_local_state(archive_root: &Path, local_rel_path: Option<&str>) -> &'static str {
    let Some(rel) = local_rel_path.filter(|s| !s.trim().is_empty()) else {
        return LOCAL_STATE_MISSING;
    };
    let Ok(full) = resolve_asset_path(archive_root, rel) else {
        return LOCAL_STATE_MISSING;
    };
    match fs::metadata(&full) {
        Ok(meta) if meta.is_file() && meta.len() > 0 => "present",
        Ok(meta) if meta.is_file() => LOCAL_STATE_CORRUPTED,
        _ => LOCAL_STATE_MISSING,
    }
}

fn load_local_tweets(db: &Database) -> Result<Vec<LocalTweetMeta>, ReconcileError> {
    let mut stmt = db
        .connection
        .prepare(
            "SELECT tweet_id, expected_media_count, legacy_unverified_tg, archived_at
             FROM tweets
             ORDER BY id ASC",
        )
        .map_err(|e| ReconcileError::Storage(e.to_string()))?;
    let rows = stmt
        .query_map([], |row| {
            let archived_at: Option<String> = row.get(3)?;
            Ok(LocalTweetMeta {
                tweet_id: row.get(0)?,
                expected_media_count: row.get(1)?,
                legacy_unverified_tg: row.get::<_, i64>(2)? != 0,
                archived_at_unix: archived_at.as_deref().and_then(parse_iso8601_to_unix),
            })
        })
        .map_err(|e| ReconcileError::Storage(e.to_string()))?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| ReconcileError::Storage(e.to_string()))
}

#[allow(clippy::too_many_arguments)]
fn persist_reconcile_outcome(
    db: &Database,
    chat_id: &str,
    provider_type: &str,
    source_label: &str,
    deliveries_to_touch: &[i64],
    deliveries_to_mark_deleted: &[i64],
    planned_backfill_deliveries: &[NewTgDelivery],
    tweets_to_mark_reconciled: &[(String, bool)],
    issues: &mut [ReconcileIssueItem],
    missing_count: usize,
    partial_count: usize,
    duplicate_count: usize,
    orphan_count: usize,
    max_remote_msg_id: Option<i64>,
    now: &str,
) -> Result<i64, ReconcileError> {
    let tx = db
        .connection
        .unchecked_transaction()
        .map_err(|e| ReconcileError::Storage(e.to_string()))?;

    for &delivery_id in deliveries_to_touch {
        tx.execute(
            "UPDATE tg_deliveries SET last_verified_at = ?1 WHERE id = ?2",
            params![now, delivery_id],
        )
        .map_err(|e| ReconcileError::Storage(e.to_string()))?;
    }

    for &delivery_id in deliveries_to_mark_deleted {
        tx.execute(
            "UPDATE tg_deliveries SET delivery_state = ?1, last_verified_at = ?2 WHERE id = ?3",
            params![DELIVERY_STATE_DELETED_REMOTE, now, delivery_id],
        )
        .map_err(|e| ReconcileError::Storage(e.to_string()))?;
    }

    for delivery in planned_backfill_deliveries {
        db.record_tg_delivery(delivery)
            .map_err(|e| ReconcileError::Storage(e.to_string()))?;
    }

    for (tweet_id, clear_legacy) in tweets_to_mark_reconciled {
        db.mark_tweet_reconciled(tweet_id, now, *clear_legacy)
            .map_err(|e| ReconcileError::Storage(e.to_string()))?;
    }

    let run_id = db
        .insert_reconcile_run(&NewReconcileRun {
            chat_id: chat_id.to_owned(),
            provider_type: provider_type.to_owned(),
            source_label: Some(source_label.to_owned()),
            missing_count: missing_count as i64,
            partial_count: partial_count as i64,
            duplicate_count: duplicate_count as i64,
            orphan_count: orphan_count as i64,
            created_at: now.to_owned(),
        })
        .map_err(|e| ReconcileError::Storage(e.to_string()))?;

    for issue in issues.iter_mut() {
        let payload_json = serde_json::to_string(&issue.payload)
            .map_err(|e| ReconcileError::Storage(e.to_string()))?;
        let issue_id = db
            .insert_reconcile_issue(&NewReconcileIssue {
                run_id,
                issue_type: issue.issue_type.clone(),
                tweet_id: issue.tweet_id.clone(),
                chat_id: issue.chat_id.clone(),
                payload_json: Some(payload_json),
                resolution: issue.resolution.clone(),
            })
            .map_err(|e| ReconcileError::Storage(e.to_string()))?;
        issue.id = Some(issue_id);
    }

    if let Some(max_id) = max_remote_msg_id {
        db.upsert_remote_sync_cursor(&RemoteSyncCursor {
            chat_id: chat_id.to_owned(),
            provider_type: provider_type.to_owned(),
            last_synced_msg_id: max_id,
            updated_at: now.to_owned(),
        })
        .map_err(|e| ReconcileError::Storage(e.to_string()))?;
    }

    tx.commit()
        .map_err(|e| ReconcileError::Storage(e.to_string()))?;
    Ok(run_id)
}
