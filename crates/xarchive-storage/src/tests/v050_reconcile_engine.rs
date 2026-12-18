//! Tw2TG v0.5.0 Batch 2 unit & integration tests:
//! - Telegram Desktop `result.json` parser & heuristic album grouper
//! - `legacy_unverified_tg` backfill & idempotent re-runs
//! - Five issue classes (`missing`, `partial_album`, `duplicate`, `orphan_remote`, `missing_local`)
//! - `Partial` scope protection against false `deleted_remote` / `missing`
//! - `dry_run` zero-mutation guarantee and JSON / Excel-friendly CSV export

use std::collections::HashSet;
use std::fs;

use rusqlite::params;
use serde_json::json;
use xarchive_core::{
    ISSUE_RESOLUTION_IGNORED, ISSUE_TYPE_DUPLICATE, ISSUE_TYPE_MISSING, ISSUE_TYPE_MISSING_LOCAL,
    ISSUE_TYPE_ORPHAN_REMOTE, ISSUE_TYPE_PARTIAL_ALBUM, ReconcileError, ReconcileOptions,
    ReconcileScope,
};

use super::temp_root;
use crate::{
    DELIVERY_SOURCE_BOT_PUSH, DELIVERY_SOURCE_RECONCILE_IMPORT, DELIVERY_STATE_ACTIVE,
    DELIVERY_STATE_DELETED_REMOTE, Database, DesktopResultJsonProvider, LOCAL_STATE_PRESENT,
    NewTgDelivery, UpsertMediaAsset, build_reconcile_retry_candidates,
    export_reconcile_report_to_string, group_remote_messages, normalize_telegram_chat_id,
    parse_desktop_result_json, reconcile_channel,
};

const CHAT_ID: &str = "-1001234567890";
const NOW: &str = "2026-12-18T10:00:00Z";

fn seed_tweet_with_assets(
    db: &Database,
    tweet_id: &str,
    asset_count: usize,
    legacy_unverified: bool,
    archived_at: &str,
) -> Vec<i64> {
    db.connection_for_test()
        .execute(
            "INSERT INTO tweets (
                tweet_id, canonical_url, tweet_type, text, archived_at,
                created_at, updated_at, expected_media_count, legacy_unverified_tg
             ) VALUES (?1, ?2, 'post', 'sample text', ?3, ?3, ?3, ?4, ?5)",
            params![
                tweet_id,
                format!("https://x.com/i/status/{tweet_id}"),
                archived_at,
                asset_count as i64,
                if legacy_unverified { 1 } else { 0 },
            ],
        )
        .expect("insert tweet");

    let mut asset_ids = Vec::with_capacity(asset_count);
    for idx in 0..asset_count {
        let id = db
            .upsert_media_asset(&UpsertMediaAsset {
                tweet_id: tweet_id.to_owned(),
                media_index: idx as i64,
                media_type: "photo".to_owned(),
                source_url: None,
                local_rel_path: Some(format!("@u/{tweet_id}/{idx}.jpg")),
                file_size: Some(1024 + idx as i64),
                sha256: None,
                width: Some(800),
                height: Some(600),
                duration_ms: None,
                local_state: LOCAL_STATE_PRESENT.to_owned(),
                now: NOW.to_owned(),
            })
            .expect("upsert media asset");
        asset_ids.push(id);
    }
    asset_ids
}

#[test]
fn desktop_result_json_parser_and_album_grouper_handle_real_export_quirks() {
    assert_eq!(
        normalize_telegram_chat_id(1234567890, "private_channel"),
        "-1001234567890"
    );
    assert_eq!(
        normalize_telegram_chat_id(-1001234567890, "public_channel"),
        "-1001234567890"
    );
    assert_eq!(normalize_telegram_chat_id(98765, "private_group"), "-98765");

    // 1. Mixed text / text_entities across x.com, twitter.com, vxtwitter.com, fxtwitter.com,
    //    service message skipped, un-downloaded media placeholder recognized,
    //    4-photo heuristic album + gap split + 12-media (10+2) continuation chunk.
    let mut messages = vec![
        json!({
            "id": 1,
            "type": "service",
            "date_unixtime": "1700000000",
            "action": "create_channel"
        }),
        // 4-photo album with mixed array `text` & `text_entities` (text_link + bold + hashtag)
        json!({
            "id": 10,
            "type": "message",
            "date_unixtime": "1700000100",
            "from_id": "channel1234567890",
            "photo": "(File not included. Change data exporting settings to download.)",
            "photo_file_size": 204800,
            "text": [
                {"type": "bold", "text": "Alice"},
                "\n",
                {"type": "text_link", "text": "原推链接", "href": "https://vxtwitter.com/alice/status/1111111111?s=20"},
                "\n",
                {"type": "hashtag", "text": "#art"}
            ],
            "text_entities": [
                {"type": "bold", "text": "Alice"},
                {"type": "plain", "text": "\n"},
                {"type": "text_link", "text": "原推链接", "href": "https://vxtwitter.com/alice/status/1111111111?s=20"},
                {"type": "plain", "text": "\n"},
                {"type": "hashtag", "text": "#art"}
            ]
        }),
        json!({
            "id": 11,
            "type": "message",
            "date_unixtime": "1700000100",
            "from_id": "channel1234567890",
            "photo": "(File not included. Change data exporting settings to download.)",
            "text": ""
        }),
        json!({
            "id": 12,
            "type": "message",
            "date_unixtime": "1700000101",
            "from_id": "channel1234567890",
            "photo": "(File not included. Change data exporting settings to download.)",
            "text": ""
        }),
        json!({
            "id": 13,
            "type": "message",
            "date_unixtime": "1700000101",
            "from_id": "channel1234567890",
            "photo": "(File not included. Change data exporting settings to download.)",
            "text": ""
        }),
        // Plain string `text` with fxtwitter + twitter.com link after time gap
        json!({
            "id": 20,
            "type": "message",
            "date_unixtime": "1700000500",
            "from_id": "channel1234567890",
            "file": "(File not included. Change data exporting settings to download.)",
            "media_type": "video_file",
            "duration_seconds": 12,
            "text": "Bob\nhttps://fxtwitter.com/bob/status/2222222222?t=abc"
        }),
        // 12-media tweet (10 + 2 split chunks, only first message has caption)
        json!({
            "id": 30,
            "type": "message",
            "date_unixtime": "1700001000",
            "from_id": "channel1234567890",
            "photo": "photos/p0.jpg",
            "text": "Twelve\nhttps://twitter.com/i/status/3333333333",
            "text_entities": [
                {"type": "plain", "text": "Twelve\n"},
                {"type": "link", "text": "https://twitter.com/i/status/3333333333"}
            ]
        }),
    ];
    for offset in 1..12 {
        messages.push(json!({
            "id": 30 + offset,
            "type": "message",
            "date_unixtime": (1700001000 + (offset / 10)).to_string(),
            "from_id": "channel1234567890",
            "photo": "(File not included. Change data exporting settings to download.)",
            "text": ""
        }));
    }

    let raw = json!({
        "name": "My Archive Channel",
        "type": "private_channel",
        "id": 1234567890,
        "messages": messages,
    })
    .to_string();

    let snapshot =
        parse_desktop_result_json("result.json", &raw, Some(CHAT_ID), ReconcileScope::Full)
            .expect("parse snapshot");
    assert_eq!(snapshot.channel_chat_id, CHAT_ID);
    assert_eq!(
        snapshot.channel_title.as_deref(),
        Some("My Archive Channel")
    );
    // Service message skipped: 4 + 1 + 12 = 17 messages
    assert_eq!(snapshot.messages.len(), 17);
    assert!(snapshot.messages.iter().all(|m| m.has_media));
    assert_eq!(snapshot.messages[0].extracted_tweet_ids, vec!["1111111111"]);
    assert_eq!(snapshot.messages[4].extracted_tweet_ids, vec!["2222222222"]);
    assert_eq!(snapshot.messages[4].media_kind.as_deref(), Some("video"));
    assert_eq!(snapshot.messages[5].extracted_tweet_ids, vec!["3333333333"]);

    let groups = group_remote_messages(&snapshot.messages, &Default::default());
    // 4-photo album, 1 video, 10-photo chunk 0, 2-photo chunk 1 => 4 groups
    assert_eq!(groups.len(), 4);
    assert_eq!(groups[0].tweet_id.as_deref(), Some("1111111111"));
    assert_eq!(groups[0].messages.len(), 4);
    assert_eq!(groups[1].tweet_id.as_deref(), Some("2222222222"));
    assert_eq!(groups[1].messages.len(), 1);
    assert_eq!(groups[2].tweet_id.as_deref(), Some("3333333333"));
    assert_eq!(groups[2].chunk_index, 0);
    assert_eq!(groups[2].messages.len(), 10);
    assert_eq!(groups[3].tweet_id.as_deref(), Some("3333333333"));
    assert_eq!(groups[3].chunk_index, 1);
    assert_eq!(groups[3].messages.len(), 2);

    // ChatIdMismatch rejection check
    let db = Database::open_in_memory().expect("db");
    let provider =
        DesktopResultJsonProvider::from_str("result.json", &raw, None, ReconcileScope::Full);
    let err = reconcile_channel(
        &db,
        &provider,
        &ReconcileOptions {
            expected_chat_id: "-1009999999999".to_owned(),
            scope: ReconcileScope::Full,
            include_local_disk_check: false,
            archive_root: None,
            dry_run: false,
            allow_chat_id_mismatch: false,
        },
        NOW,
    )
    .expect_err("must reject mismatched channel");
    assert!(matches!(err, ReconcileError::ChatIdMismatch { .. }));

    // Also verify 12-media split does NOT produce false duplicates in engine
    seed_tweet_with_assets(&db, "3333333333", 12, true, "2026-12-01T00:00:00Z");
    let report = reconcile_channel(
        &db,
        &provider,
        &ReconcileOptions {
            expected_chat_id: CHAT_ID.to_owned(),
            scope: ReconcileScope::Full,
            include_local_disk_check: false,
            archive_root: None,
            dry_run: false,
            allow_chat_id_mismatch: false,
        },
        NOW,
    )
    .expect("reconcile 12-media");
    assert_eq!(report.duplicate_count, 0);
    assert_eq!(report.partial_count, 0);
    assert_eq!(report.missing_count, 0);
    assert_eq!(report.deliveries_backfilled, 12);
}

#[test]
fn legacy_unverified_tg_backfill_and_idempotent_reruns() {
    let db = Database::open_in_memory().expect("db");
    let _full_assets = seed_tweet_with_assets(&db, "5001", 4, true, "2026-12-01T00:00:00Z");
    let partial_assets = seed_tweet_with_assets(&db, "5002", 4, true, "2026-12-02T00:00:00Z");
    let _deleted_assets = seed_tweet_with_assets(&db, "5003", 2, true, "2026-12-03T00:00:00Z");

    let raw = json!({
        "name": "Archive",
        "type": "private_channel",
        "id": 1234567890,
        "messages": [
            // Tweet 5001: all 4 photos present
            {"id": 101, "type": "message", "date_unixtime": "1701388800", "photo": "p1.jpg", "text": "https://x.com/i/status/5001"},
            {"id": 102, "type": "message", "date_unixtime": "1701388800", "photo": "p2.jpg", "text": ""},
            {"id": 103, "type": "message", "date_unixtime": "1701388801", "photo": "p3.jpg", "text": ""},
            {"id": 104, "type": "message", "date_unixtime": "1701388801", "photo": "p4.jpg", "text": ""},
            // Tweet 5002: only 3 of 4 photos present
            {"id": 201, "type": "message", "date_unixtime": "1701475200", "photo": "p1.jpg", "text": "https://x.com/i/status/5002"},
            {"id": 202, "type": "message", "date_unixtime": "1701475200", "photo": "p2.jpg", "text": ""},
            {"id": 203, "type": "message", "date_unixtime": "1701475200", "photo": "p3.jpg", "text": ""}
            // Tweet 5003: absent from channel
        ]
    })
    .to_string();

    let provider = DesktopResultJsonProvider::from_str(
        "result.json",
        &raw,
        Some(CHAT_ID.to_owned()),
        ReconcileScope::Full,
    );
    let options = ReconcileOptions {
        expected_chat_id: CHAT_ID.to_owned(),
        scope: ReconcileScope::Full,
        include_local_disk_check: false,
        archive_root: None,
        dry_run: false,
        allow_chat_id_mismatch: false,
    };

    let report1 = reconcile_channel(&db, &provider, &options, NOW).expect("first run");
    assert!(report1.run_id.is_some());
    assert_eq!(report1.legacy_tweets_backfilled, 3);
    assert_eq!(report1.deliveries_backfilled, 7);
    assert_eq!(report1.partial_count, 1);
    assert_eq!(report1.missing_count, 1);
    assert_eq!(report1.duplicate_count, 0);
    assert_eq!(report1.orphan_count, 0);

    // Check tweet 5001: 4 reconcile_import deliveries, legacy flag cleared
    let d5001 = db
        .list_tg_deliveries_for_tweet("5001", Some(CHAT_ID))
        .expect("list 5001");
    assert_eq!(d5001.len(), 4);
    assert!(
        d5001
            .iter()
            .all(|d| d.source == DELIVERY_SOURCE_RECONCILE_IMPORT)
    );
    assert!(
        !db.get_tweet_ledger_flags("5001")
            .unwrap()
            .unwrap()
            .legacy_unverified_tg
    );

    // Check tweet 5002: 3 deliveries, partial_album points to 4th asset
    let d5002 = db
        .list_tg_deliveries_for_tweet("5002", Some(CHAT_ID))
        .expect("list 5002");
    assert_eq!(d5002.len(), 3);
    assert!(
        !db.get_tweet_ledger_flags("5002")
            .unwrap()
            .unwrap()
            .legacy_unverified_tg
    );
    let partial_issue = report1
        .issues
        .iter()
        .find(|i| i.issue_type == ISSUE_TYPE_PARTIAL_ALBUM)
        .expect("partial issue");
    assert_eq!(partial_issue.tweet_id.as_deref(), Some("5002"));
    assert_eq!(
        partial_issue.payload["missing_media_asset_ids"],
        json!([partial_assets[3]])
    );

    // Check tweet 5003: legacy flag cleared, reported as missing
    assert!(
        !db.get_tweet_ledger_flags("5003")
            .unwrap()
            .unwrap()
            .legacy_unverified_tg
    );
    let missing_issue = report1
        .issues
        .iter()
        .find(|i| i.issue_type == ISSUE_TYPE_MISSING)
        .expect("missing issue");
    assert_eq!(missing_issue.tweet_id.as_deref(), Some("5003"));

    // Idempotent second run with exact same result.json
    let report2 =
        reconcile_channel(&db, &provider, &options, "2026-12-18T11:00:00Z").expect("second run");
    assert_eq!(report2.deliveries_backfilled, 0);
    assert_eq!(report2.legacy_tweets_backfilled, 0);
    assert_eq!(report2.partial_count, 1);
    assert_eq!(report2.missing_count, 1);
    assert_eq!(db.list_tg_deliveries_for_chat(CHAT_ID).unwrap().len(), 7);
}

#[test]
fn detects_all_five_issue_classes_remote_deletions_and_builds_retry_plan() {
    let root = temp_root();
    fs::create_dir_all(root.join("@u/6001")).expect("dir 6001");
    fs::create_dir_all(root.join("@u/6002")).expect("dir 6002");
    // 6001: 4 files on disk (index 0,1 present; index 2 corrupted 0 bytes; index 3 missing)
    fs::write(root.join("@u/6001/0.jpg"), b"img0").unwrap();
    fs::write(root.join("@u/6001/1.jpg"), b"img1").unwrap();
    fs::write(root.join("@u/6001/2.jpg"), b"").unwrap(); // 0-byte corrupted
    // index 3 intentionally not created => missing
    // 6002: 2 files present
    fs::write(root.join("@u/6002/0.jpg"), b"img0").unwrap();
    fs::write(root.join("@u/6002/1.jpg"), b"img1").unwrap();

    let db = Database::open_in_memory().expect("db");
    let assets_6001 = seed_tweet_with_assets(&db, "6001", 4, false, "2026-12-01T00:00:00Z");
    let assets_6002 = seed_tweet_with_assets(&db, "6002", 2, false, "2026-12-02T00:00:00Z");

    // Pre-record 4 active deliveries for 6001 (msgs 301..304)
    for (idx, &asset_id) in assets_6001.iter().enumerate() {
        db.record_tg_delivery(&NewTgDelivery {
            tweet_id: "6001".to_owned(),
            media_asset_id: Some(asset_id),
            chat_id: CHAT_ID.to_owned(),
            message_id: 301 + idx as i64,
            media_group_id: Some("grp-6001".to_owned()),
            group_chunk_index: 0,
            is_caption_carrier: idx == 0,
            upload_mode: "photo".to_owned(),
            file_unique_id: Some(format!("u-{idx}")),
            caption_template_ver: Some("v0.5.0-created_at".to_owned()),
            delivery_state: DELIVERY_STATE_ACTIVE.to_owned(),
            source: DELIVERY_SOURCE_BOT_PUSH.to_owned(),
            sent_at: "2026-12-01T01:00:00Z".to_owned(),
            last_verified_at: None,
        })
        .expect("record 6001");
    }
    // Pre-record 2 active deliveries for 6002 (msgs 401..402)
    for (idx, &asset_id) in assets_6002.iter().enumerate() {
        db.record_tg_delivery(&NewTgDelivery {
            tweet_id: "6002".to_owned(),
            media_asset_id: Some(asset_id),
            chat_id: CHAT_ID.to_owned(),
            message_id: 401 + idx as i64,
            media_group_id: Some("grp-6002".to_owned()),
            group_chunk_index: 0,
            is_caption_carrier: idx == 0,
            upload_mode: "photo".to_owned(),
            file_unique_id: None,
            caption_template_ver: None,
            delivery_state: DELIVERY_STATE_ACTIVE.to_owned(),
            source: DELIVERY_SOURCE_BOT_PUSH.to_owned(),
            sent_at: "2026-12-02T01:00:00Z".to_owned(),
            last_verified_at: None,
        })
        .expect("record 6002");
    }

    // Remote snapshot:
    // - 6001 has msgs 301, 302, 304 (msg 303 deleted remotely!)
    // - 6002 has original 401..402 PLUS duplicate resend 411..412
    // - Unknown tweet 9999 (orphan) + captionless media 505 (orphan)
    let raw = json!({
        "name": "Archive",
        "type": "private_channel",
        "id": 1234567890,
        "messages": [
            {"id": 301, "type": "message", "date_unixtime": "1701392400", "photo": "a.jpg", "text": "https://x.com/i/status/6001"},
            {"id": 302, "type": "message", "date_unixtime": "1701392400", "photo": "b.jpg", "text": ""},
            {"id": 304, "type": "message", "date_unixtime": "1701392400", "photo": "d.jpg", "text": ""},
            {"id": 401, "type": "message", "date_unixtime": "1701478800", "photo": "e.jpg", "text": "https://x.com/i/status/6002"},
            {"id": 402, "type": "message", "date_unixtime": "1701478800", "photo": "f.jpg", "text": ""},
            {"id": 411, "type": "message", "date_unixtime": "1701480000", "photo": "e2.jpg", "text": "https://x.com/i/status/6002"},
            {"id": 412, "type": "message", "date_unixtime": "1701480000", "photo": "f2.jpg", "text": ""},
            {"id": 501, "type": "message", "date_unixtime": "1701500000", "photo": "x.jpg", "text": "https://x.com/i/status/9999"},
            {"id": 505, "type": "message", "date_unixtime": "1701510000", "photo": "y.jpg", "text": ""}
        ]
    })
    .to_string();

    let provider = DesktopResultJsonProvider::from_str(
        "result.json",
        &raw,
        Some(CHAT_ID.to_owned()),
        ReconcileScope::Full,
    );
    let report = reconcile_channel(
        &db,
        &provider,
        &ReconcileOptions {
            expected_chat_id: CHAT_ID.to_owned(),
            scope: ReconcileScope::Full,
            include_local_disk_check: true,
            archive_root: Some(root.clone()),
            dry_run: false,
            allow_chat_id_mismatch: false,
        },
        NOW,
    )
    .expect("reconcile");

    assert_eq!(report.deliveries_marked_deleted, 1);
    assert_eq!(report.partial_count, 1);
    assert_eq!(report.duplicate_count, 1);
    assert_eq!(report.orphan_count, 2);
    assert_eq!(report.missing_local_count, 2);

    // Verify msg 303 is now deleted_remote
    let d6001 = db
        .list_tg_deliveries_for_tweet("6001", Some(CHAT_ID))
        .unwrap();
    let msg_303 = d6001.iter().find(|d| d.message_id == 303).unwrap();
    assert_eq!(msg_303.delivery_state, DELIVERY_STATE_DELETED_REMOTE);

    // Partial issue must pinpoint assets_6001[2] (the 3rd asset)
    let partial = report
        .issues
        .iter()
        .find(|i| i.issue_type == ISSUE_TYPE_PARTIAL_ALBUM)
        .unwrap();
    assert_eq!(
        partial.payload["missing_media_asset_ids"],
        json!([assets_6001[2]])
    );

    // Duplicate issue must have disjoint keep_message_ids and duplicate_message_ids
    let dup = report
        .issues
        .iter()
        .find(|i| i.issue_type == ISSUE_TYPE_DUPLICATE)
        .unwrap();
    let keep: HashSet<i64> = dup.payload["keep_message_ids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_i64().unwrap())
        .collect();
    let dups: HashSet<i64> = dup.payload["duplicate_message_ids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_i64().unwrap())
        .collect();
    assert_eq!(keep, HashSet::from([401, 402]));
    assert_eq!(dups, HashSet::from([411, 412]));
    assert!(keep.is_disjoint(&dups));

    // Orphan issues
    let orphans: Vec<_> = report
        .issues
        .iter()
        .filter(|i| i.issue_type == ISSUE_TYPE_ORPHAN_REMOTE)
        .collect();
    assert_eq!(orphans.len(), 2);

    // Missing local issues (1 corrupted + 1 missing)
    let local_issues: Vec<_> = report
        .issues
        .iter()
        .filter(|i| i.issue_type == ISSUE_TYPE_MISSING_LOCAL)
        .collect();
    assert_eq!(local_issues.len(), 2);

    // Retry candidates extraction & resolution filtering
    let run_id = report.run_id.unwrap();
    let candidates = build_reconcile_retry_candidates(&db, run_id, None).unwrap();
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].tweet_id, "6001");
    assert_eq!(candidates[0].missing_media_asset_ids, vec![assets_6001[2]]);

    db.update_reconcile_issue_resolution(&[candidates[0].issue_id], ISSUE_RESOLUTION_IGNORED)
        .unwrap();
    let after_ignore = build_reconcile_retry_candidates(&db, run_id, None).unwrap();
    assert!(after_ignore.is_empty());

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn partial_scope_protects_historical_deliveries_and_tweets() {
    let db = Database::open_in_memory().expect("db");
    // Old tweet from 30 days ago (2026-11-18) with active delivery
    let old_assets = seed_tweet_with_assets(&db, "7001", 1, false, "2026-11-18T00:00:00Z");
    // Old undelivered tweet from 30 days ago
    let _old_unsent = seed_tweet_with_assets(&db, "7002", 1, false, "2026-11-18T00:00:00Z");
    // Recent tweet inside the 7-day window (2026-12-15)
    let _recent_unsent = seed_tweet_with_assets(&db, "7003", 1, false, "2026-12-15T00:00:00Z");

    db.record_tg_delivery(&NewTgDelivery {
        tweet_id: "7001".to_owned(),
        media_asset_id: Some(old_assets[0]),
        chat_id: CHAT_ID.to_owned(),
        message_id: 50,
        media_group_id: None,
        group_chunk_index: 0,
        is_caption_carrier: true,
        upload_mode: "photo".to_owned(),
        file_unique_id: None,
        caption_template_ver: None,
        delivery_state: DELIVERY_STATE_ACTIVE.to_owned(),
        source: DELIVERY_SOURCE_BOT_PUSH.to_owned(),
        sent_at: "2026-11-18T00:05:00Z".to_owned(),
        last_verified_at: None,
    })
    .unwrap();

    // 7-day partial export (2026-12-11 .. 2026-12-18) with empty messages
    let scope = ReconcileScope::Partial {
        min_date_unix: Some(1_796_947_200), // 2026-12-11T00:00:00Z
        max_date_unix: Some(1_797_552_000), // 2026-12-18T00:00:00Z
        min_message_id: None,
        max_message_id: None,
    };
    let raw = json!({
        "name": "Archive",
        "type": "private_channel",
        "id": 1234567890,
        "messages": []
    })
    .to_string();

    let provider = DesktopResultJsonProvider::from_str(
        "recent.json",
        &raw,
        Some(CHAT_ID.to_owned()),
        scope.clone(),
    );
    let report = reconcile_channel(
        &db,
        &provider,
        &ReconcileOptions {
            expected_chat_id: CHAT_ID.to_owned(),
            scope,
            include_local_disk_check: false,
            archive_root: None,
            dry_run: false,
            allow_chat_id_mismatch: false,
        },
        NOW,
    )
    .expect("partial reconcile");

    // Historical delivery 50 must remain ACTIVE, NOT deleted_remote!
    assert_eq!(report.deliveries_marked_deleted, 0);
    let d7001 = db
        .list_tg_deliveries_for_tweet("7001", Some(CHAT_ID))
        .unwrap();
    assert_eq!(d7001[0].delivery_state, DELIVERY_STATE_ACTIVE);

    // Only recent tweet 7003 is reported missing; 7001 & 7002 are protected
    assert_eq!(report.missing_count, 1);
    assert_eq!(report.issues[0].tweet_id.as_deref(), Some("7003"));
}

#[test]
fn dry_run_leaves_database_untouched_and_export_handles_utf8_csv_escaping() {
    let db = Database::open_in_memory().expect("db");
    seed_tweet_with_assets(&db, "8001", 2, true, "2026-12-10T00:00:00Z");

    let raw = json!({
        "name": "Archive",
        "type": "private_channel",
        "id": 1234567890,
        "messages": [
            {"id": 901, "type": "message", "date_unixtime": "1702166400", "photo": "a.jpg", "text": "https://x.com/i/status/8001"},
            {"id": 902, "type": "message", "date_unixtime": "1702166400", "photo": "b.jpg", "text": ""},
            {"id": 999, "type": "message", "date_unixtime": "1702166500", "photo": "c.jpg", "text": "中文标题, 带逗号和\"引号\""}
        ]
    })
    .to_string();

    let provider = DesktopResultJsonProvider::from_str(
        "result.json",
        &raw,
        Some(CHAT_ID.to_owned()),
        ReconcileScope::Full,
    );

    // 1. dry_run = true must not write anything to SQLite
    let dry_report = reconcile_channel(
        &db,
        &provider,
        &ReconcileOptions {
            expected_chat_id: CHAT_ID.to_owned(),
            scope: ReconcileScope::Full,
            include_local_disk_check: false,
            archive_root: None,
            dry_run: true,
            allow_chat_id_mismatch: false,
        },
        NOW,
    )
    .expect("dry run");
    assert!(dry_report.dry_run);
    assert!(dry_report.run_id.is_none());
    assert_eq!(dry_report.deliveries_backfilled, 2);
    assert_eq!(dry_report.orphan_count, 1);

    assert!(db.list_tg_deliveries_for_chat(CHAT_ID).unwrap().is_empty());
    assert!(
        db.get_tweet_ledger_flags("8001")
            .unwrap()
            .unwrap()
            .legacy_unverified_tg
    );
    assert!(db.list_reconcile_runs(10).unwrap().is_empty());

    // 2. Real run + JSON/CSV export verification
    let real_report = reconcile_channel(
        &db,
        &provider,
        &ReconcileOptions {
            expected_chat_id: CHAT_ID.to_owned(),
            scope: ReconcileScope::Full,
            include_local_disk_check: false,
            archive_root: None,
            dry_run: false,
            allow_chat_id_mismatch: false,
        },
        NOW,
    )
    .expect("real run");
    let run_id = real_report.run_id.expect("run_id");

    let json_out = export_reconcile_report_to_string(&db, run_id, "json").expect("json export");
    let parsed: serde_json::Value = serde_json::from_str(&json_out).expect("valid json");
    assert_eq!(parsed["run"]["id"], run_id);
    assert_eq!(parsed["issues"].as_array().unwrap().len(), 1);

    let csv_out = export_reconcile_report_to_string(&db, run_id, "csv").expect("csv export");
    assert!(
        csv_out.starts_with('\u{FEFF}'),
        "CSV must start with UTF-8 BOM"
    );
    assert!(csv_out.contains("中文标题"));
    // JSON payload inside CSV contains quotes/commas and must be RFC 4180 escaped
    assert!(csv_out.contains("\"\"caption_excerpt\"\""));
}
