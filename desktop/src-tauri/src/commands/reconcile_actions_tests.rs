use super::*;
use xarchive_core::{ISSUE_TYPE_MISSING, ISSUE_TYPE_MISSING_LOCAL, ISSUE_TYPE_PARTIAL_ALBUM};
use xarchive_storage::{
    DELIVERY_SOURCE_BOT_PUSH, DELIVERY_STATE_ACTIVE, LOCAL_STATE_PRESENT, NewReconcileIssue,
    NewReconcileRun, NewTgDelivery, UpsertMediaAsset,
};
use xarchive_telegram::{OutboxState, TelegramOutboxStore};

fn temp_archive_root(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xarchive-reconcile-act-{name}-{}-{}",
        std::process::id(),
        crate::runtime::timestamp_marker()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn seed_active_bot(db: &Database) -> String {
    let bot_id = "telegram-bot:9001".to_owned();
    let generation = db
        .prepare_telegram_credential_generation(&bot_id, "ref-9001", "2026-12-18T00:00:00Z")
        .unwrap();
    db.activate_telegram_credential_generation(generation, None)
        .unwrap();
    bot_id
}

fn enabled_telegram_config() -> TelegramConfig {
    TelegramConfig {
        enabled: true,
        chat_id: "-100555666".to_owned(),
        ..Default::default()
    }
}

#[test]
fn enqueue_retry_skips_missing_local_reuses_active_and_respects_429_pause() {
    let root = temp_archive_root("retry");
    let db = Database::open_in_memory().unwrap();
    let bot_id = seed_active_bot(&db);
    let telegram = enabled_telegram_config();

    db.insert_tweet(
        "70001",
        "https://x.com/alice/status/70001",
        "post",
        "tweet one",
        "2026-12-18T00:00:00Z",
    )
    .unwrap();
    db.insert_tweet(
        "70002",
        "https://x.com/alice/status/70002",
        "post",
        "tweet two 4 photos",
        "2026-12-18T00:00:00Z",
    )
    .unwrap();

    let p1 = root.join("Tweets/alice/70001/01.jpg");
    std::fs::create_dir_all(p1.parent().unwrap()).unwrap();
    std::fs::write(&p1, b"valid-image-bytes").unwrap();

    let a1 = db
        .upsert_media_asset(&UpsertMediaAsset {
            tweet_id: "70001".into(),
            media_index: 1,
            media_type: "photo".into(),
            source_url: None,
            local_rel_path: Some("Tweets/alice/70001/01.jpg".into()),
            file_size: Some(17),
            sha256: None,
            width: None,
            height: None,
            duration_ms: None,
            local_state: LOCAL_STATE_PRESENT.into(),
            now: "2026-12-18T00:00:00Z".into(),
        })
        .unwrap();
    let a2_missing = db
        .upsert_media_asset(&UpsertMediaAsset {
            tweet_id: "70001".into(),
            media_index: 2,
            media_type: "photo".into(),
            source_url: None,
            local_rel_path: Some("Tweets/alice/70001/02.jpg".into()),
            file_size: Some(0),
            sha256: None,
            width: None,
            height: None,
            duration_ms: None,
            local_state: LOCAL_STATE_MISSING.into(),
            now: "2026-12-18T00:00:00Z".into(),
        })
        .unwrap();

    let mut t2_assets = Vec::new();
    for idx in 1..=4 {
        let rel = format!("Tweets/alice/70002/{idx:02}.jpg");
        let full = root.join(&rel);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(&full, format!("photo-{idx}")).unwrap();
        let id = db
            .upsert_media_asset(&UpsertMediaAsset {
                tweet_id: "70002".into(),
                media_index: idx,
                media_type: "photo".into(),
                source_url: None,
                local_rel_path: Some(rel),
                file_size: Some(7),
                sha256: None,
                width: None,
                height: None,
                duration_ms: None,
                local_state: LOCAL_STATE_PRESENT.into(),
                now: "2026-12-18T00:00:00Z".into(),
            })
            .unwrap();
        t2_assets.push(id);
        if idx != 3 {
            db.record_tg_delivery(&NewTgDelivery {
                tweet_id: "70002".into(),
                media_asset_id: Some(id),
                chat_id: "-100555666".into(),
                message_id: 3000 + idx,
                media_group_id: Some("mg-70002".into()),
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
    }

    let run_id = db
        .insert_reconcile_run(&NewReconcileRun {
            chat_id: "-100555666".into(),
            provider_type: "desktop_result_json".into(),
            source_label: Some("result.json".into()),
            missing_count: 1,
            partial_count: 1,
            duplicate_count: 0,
            orphan_count: 0,
            created_at: "2026-12-18T01:00:00Z".into(),
        })
        .unwrap();
    let i1 = db
        .insert_reconcile_issue(&NewReconcileIssue {
            run_id,
            issue_type: ISSUE_TYPE_MISSING.into(),
            tweet_id: Some("70001".into()),
            chat_id: "-100555666".into(),
            payload_json: Some(
                serde_json::json!({
                    "expected_count": 2,
                    "missing_media_asset_ids": [a1, a2_missing],
                    "reason": "never_delivered"
                })
                .to_string(),
            ),
            resolution: Some("open".into()),
        })
        .unwrap();
    let i2 = db
        .insert_reconcile_issue(&NewReconcileIssue {
            run_id,
            issue_type: ISSUE_TYPE_PARTIAL_ALBUM.into(),
            tweet_id: Some("70002".into()),
            chat_id: "-100555666".into(),
            payload_json: Some(
                serde_json::json!({
                    "expected_count": 4,
                    "active_count": 3,
                    "missing_media_asset_ids": [t2_assets[2]],
                    "present_message_ids": [3001, 3002, 3004]
                })
                .to_string(),
            ),
            resolution: Some("open".into()),
        })
        .unwrap();
    db.insert_reconcile_issue(&NewReconcileIssue {
        run_id,
        issue_type: ISSUE_TYPE_MISSING_LOCAL.into(),
        tweet_id: Some("70001".into()),
        chat_id: "-100555666".into(),
        payload_json: None,
        resolution: Some("open".into()),
    })
    .unwrap();

    // Simulate an active 429 FloodWait in telegram_outbox until 2026-12-18T02:00:00Z.
    let dummy = xarchive_telegram::plan_text_send(
        "-100555666".to_owned(),
        None,
        "rate limit seed",
        "seed-429".to_owned(),
    )
    .to_outbox_entry(&bot_id, "", None, 1, 3, 0, "2026-12-18T00:50:00Z")
    .unwrap();
    let seed_id = db.enqueue_outbox(dummy).unwrap();
    let claimed = db
        .claim_outbox(
            &bot_id,
            "seed-429",
            "claim-seed",
            "2026-12-18T00:51:00Z",
            "2026-12-18T00:56:00Z",
        )
        .unwrap();
    if claimed.is_none() {
        db.authorize_telegram_resume(1, &[seed_id], "2026-12-18T00:50:00Z")
            .unwrap();
        db.claim_outbox(
            &bot_id,
            "seed-429",
            "claim-seed",
            "2026-12-18T00:51:00Z",
            "2026-12-18T00:56:00Z",
        )
        .unwrap()
        .expect("seed claimed");
    }
    db.record_outbox_retry(
        "claim-seed",
        "2026-12-18T02:00:00Z",
        Some(429),
        "Too Many Requests",
        "2026-12-18T00:52:00Z",
    )
    .unwrap();

    let res1 = enqueue_reconcile_retry_jobs_core(
        &db,
        &root,
        &telegram,
        run_id,
        Some(&[i1, i2]),
        false,
        "2026-12-18T01:05:00Z",
    )
    .unwrap();
    assert_eq!(res1.enqueued_count, 2);
    assert_eq!(res1.reused_existing_count, 0);
    assert_eq!(res1.skipped_missing_local.len(), 1);
    assert_eq!(
        res1.skipped_missing_local[0].media_asset_ids,
        vec![a2_missing]
    );
    assert!(res1.queue_is_rate_limited);
    assert_eq!(
        res1.rate_limit_resume_at.as_deref(),
        Some("2026-12-18T02:00:00Z")
    );

    let t2_row = db.tweet_row_id("70002").unwrap();
    let t2_outbox = db.list_outbox_for_tweet(&bot_id, t2_row).unwrap();
    assert_eq!(t2_outbox.len(), 1);
    assert_eq!(t2_outbox[0].state, OutboxState::RetryWait);
    assert_eq!(
        t2_outbox[0].next_retry_at.as_deref(),
        Some("2026-12-18T02:00:00Z")
    );

    let payload: xarchive_telegram::SendPayload =
        serde_json::from_str(t2_outbox[0].payload_json.as_deref().unwrap()).unwrap();
    match &payload {
        xarchive_telegram::SendPayload::Media { items, .. } => {
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].file_name, "03.jpg");
        }
        other => panic!("expected Media payload, got {other:?}"),
    }

    let issues = db
        .list_reconcile_issues(run_id, None, Some(ISSUE_RESOLUTION_QUEUED_RETRY))
        .unwrap();
    assert_eq!(issues.len(), 2);

    let res2 = enqueue_reconcile_retry_jobs_core(
        &db,
        &root,
        &telegram,
        run_id,
        Some(&[i1, i2]),
        false,
        "2026-12-18T01:06:00Z",
    )
    .unwrap();
    assert_eq!(res2.enqueued_count, 0);
    assert_eq!(res2.reused_existing_count, 2);

    let missing_local_map = db.count_reconcile_missing_local_by_run(&[run_id]).unwrap();
    assert_eq!(missing_local_map.get(&run_id).copied(), Some(1));
    assert_eq!(db.count_legacy_unverified_tg_tweets().unwrap(), 0);

    let _ = std::fs::remove_dir_all(root);
}
