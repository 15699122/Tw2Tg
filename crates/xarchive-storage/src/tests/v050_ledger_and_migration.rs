//! Tw2TG v0.5.0 Batch 1 automated tests:
//! 1. Fresh DB initialization (`PRAGMA user_version`, tables, partial unique index)
//! 2. In-place upgrade of a real v0.4.x SQLite fixture (`.bak` backup, zero data
//!    loss, `legacy_unverified_tg = 1` vs `0`, no fabricated `message_id = 0`)
//! 3. `tg_deliveries` idempotency, partial unique index enforcement, and
//!    `deleted_remote` -> new `active` re-upload
//! 4. `asset_scanner` POSIX path normalization, `present`/`corrupted`/`missing`
//!    detection, idempotent re-scan, and lazy SHA-256 backfill
//! 5. Migration snapshot v0.4.x (`schema_version` omitted / `1`) -> v0.5.0
//!    adapter, v2 cross-directory roundtrip, secret exclusion (`bot_token`,
//!    `api_hash`, `mtproto_session`, `*.session`), and `schema_version: 99` guard.

use super::*;
use rusqlite::Connection;
use xarchive_core::{
    ARCHIVE_MIGRATION_DIR, ARCHIVE_MIGRATION_FILE, ARCHIVE_MIGRATION_MANIFEST_FILE,
    ARCHIVE_MIGRATION_MIN_COMPATIBLE_APP, ARCHIVE_MIGRATION_SCHEMA_VERSION, ArchiveAuthor,
    ArchiveMedia, MigrationManifest, MigrationProxySettings, MigrationSettings,
    MigrationTelegramSettings, sanitize_proxy_for_migration,
};

fn unique_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xarchive-v050-{label}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// 1. Fresh DB initialization test.
#[test]
fn v050_fresh_database_sets_user_version_and_creates_all_tables_and_indexes() {
    let db = Database::open_in_memory().expect("open fresh db");
    assert_eq!(
        db.user_version().expect("user_version"),
        crate::migrations::TARGET_USER_VERSION
    );

    let conn = db.connection_for_test();
    for table in [
        "media_assets",
        "tg_deliveries",
        "reconcile_runs",
        "reconcile_issues",
        "remote_sync_cursors",
    ] {
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
                [table],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, 1, "expected table {table} to exist");
    }

    let partial_idx_sql: String = conn
        .query_row(
            "SELECT sql FROM sqlite_master WHERE type = 'index' AND name = 'idx_tg_active_asset_delivery'",
            [],
            |row| row.get(0),
        )
        .expect("partial unique index exists");
    assert!(
        partial_idx_sql.contains("delivery_state = 'active'")
            && partial_idx_sql.contains("media_asset_id IS NOT NULL"),
        "unexpected partial index definition: {partial_idx_sql}"
    );
}

/// 2. Real v0.4.x fixture in-place upgrade test.
#[test]
fn v050_inplace_upgrade_from_v04x_creates_backup_preserves_data_and_flags_legacy_tg() {
    let root = unique_dir("upgrade-v04x");
    let db_path = root.join("tw2tg.db");

    // Build an authentic v0.4.x database (migrations 0001..=0022, user_version = 0).
    {
        let conn = Connection::open(&db_path).expect("create v04x db");
        conn.execute_batch(
            "PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;
             CREATE TABLE schema_migrations (version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL);",
        )
        .unwrap();
        for (idx, sql) in connection::MIGRATIONS.iter().take(22).enumerate() {
            let ver = (idx + 1) as i64;
            conn.execute_batch(sql).unwrap();
            conn.execute(
                "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, '2026-12-01T00:00:00Z')",
                [ver],
            )
            .unwrap();
        }
        let uv: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(uv, 0);

        // Seed user, 2 tweets (tweet-pushed & tweet-unpushed), tags, job, and SENT outbox row.
        conn.execute_batch(
            "INSERT INTO users (id, x_user_id, stable_directory_name, first_seen_at, last_seen_at, created_at, updated_at)
             VALUES (1, '42', 'alice', '2026-12-01T00:00:00Z', '2026-12-01T00:00:00Z', '2026-12-01T00:00:00Z', '2026-12-01T00:00:00Z');

             INSERT INTO tweets (id, tweet_id, user_id, canonical_url, tweet_type, text, archive_directory, archived_at, created_at, updated_at)
             VALUES
               (10, '10001', 1, 'https://x.com/alice/status/10001', 'post', 'pushed tweet', 'Tweets/alice/10001', '2026-12-01T01:00:00Z', '2026-12-01T00:00:00Z', '2026-12-01T01:00:00Z'),
               (11, '10002', 1, 'https://x.com/alice/status/10002', 'post', 'unpushed tweet', 'Tweets/alice/10002', '2026-12-01T02:00:00Z', '2026-12-01T00:00:00Z', '2026-12-01T02:00:00Z');

             INSERT INTO tags (id, name, created_at) VALUES (1, 'art', '2026-12-01T00:00:00Z');
             INSERT INTO tweet_tags (tweet_id, tag_id) VALUES (10, 1);

             INSERT INTO jobs (id, tweet_id, job_type, state, created_at, updated_at)
             VALUES ('job-v04-1', 10, 'archive', 'DONE', '2026-12-01T00:00:00Z', '2026-12-01T01:00:00Z');

             INSERT INTO telegram_outbox (
                bot_identity, target_scope, chat_id, idempotency_key, request_fingerprint,
                message_kind, tweet_id, state, attempt_count, request_started,
                telegram_message_id, created_at, updated_at
             ) VALUES (
                'telegram-bot:42', '-10012345:none', '-10012345', 'tweet-10:media:0', 'fp-10',
                'photo', 10, 'SENT', 1, 1, '555', '2026-12-01T01:05:00Z', '2026-12-01T01:05:00Z'
             );",
        )
        .unwrap();
    }

    // Upgrade in place via Database::open.
    let db = Database::open(&db_path).expect("upgrade v04x -> v050");
    assert_eq!(
        db.user_version().unwrap(),
        crate::migrations::TARGET_USER_VERSION
    );

    // Verify automatic `.v04.<ts>.bak` backup in sibling `backups/` directory.
    let backup_dir = root.join("backups");
    let backups: Vec<_> = fs::read_dir(&backup_dir)
        .expect("backups dir exists")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|name| name.starts_with("tw2tg.db.v04.") && name.ends_with(".bak"))
        .collect();
    assert_eq!(backups.len(), 1, "expected 1 pre-upgrade .bak: {backups:?}");

    // Verify zero data loss for tweets, tags, jobs.
    let detail_1 = db.get_archived_tweet_detail("10001").unwrap().unwrap();
    assert!(detail_1.card.tags.contains(&"art".to_owned()));
    assert!(
        db.get_archived_tweet_detail("10002")
            .unwrap()
            .unwrap()
            .card
            .tweet_id
            == "10002"
    );
    let job_count: i64 = db
        .connection_for_test()
        .query_row(
            "SELECT COUNT(*) FROM jobs WHERE id = 'job-v04-1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(job_count, 1);

    // Verify legacy_unverified_tg flags and zero fabricated message_id=0 rows.
    let flags_1 = db.get_tweet_ledger_flags("10001").unwrap().unwrap();
    let flags_2 = db.get_tweet_ledger_flags("10002").unwrap().unwrap();
    assert!(flags_1.legacy_unverified_tg, "pushed tweet must be flagged");
    assert!(!flags_2.legacy_unverified_tg, "unpushed tweet must stay 0");
    assert!(
        db.list_tg_deliveries_for_tweet("10001", None)
            .unwrap()
            .is_empty(),
        "must never fabricate message_id=0 rows during migration"
    );
    assert_eq!(
        db.list_legacy_unverified_tg_tweets(10).unwrap(),
        vec!["10001".to_owned()]
    );

    let _ = fs::remove_dir_all(root);
}

/// 3. Ledger idempotency, partial unique index, and `deleted_remote` re-upload.
#[test]
fn v050_tg_deliveries_enforces_active_uniqueness_and_allows_reupload_after_deleted_remote() {
    let db = Database::open_in_memory().unwrap();
    let asset_id = db
        .upsert_media_asset(&UpsertMediaAsset {
            tweet_id: "20001".into(),
            media_index: 1,
            media_type: "photo".into(),
            source_url: None,
            local_rel_path: Some("Tweets/alice/20001/01.jpg".into()),
            file_size: Some(1024),
            sha256: None,
            width: None,
            height: None,
            duration_ms: None,
            local_state: LOCAL_STATE_PRESENT.into(),
            now: "2026-12-18T10:00:00Z".into(),
        })
        .unwrap();

    let first_id = db
        .record_tg_delivery(&NewTgDelivery {
            tweet_id: "20001".into(),
            media_asset_id: Some(asset_id),
            chat_id: "-100999888777".into(),
            message_id: 1001,
            media_group_id: Some("grp-1".into()),
            group_chunk_index: 0,
            is_caption_carrier: true,
            upload_mode: "photo".into(),
            file_unique_id: Some("uniq-a".into()),
            caption_template_ver: Some("v0.5.0-created_at".into()),
            delivery_state: DELIVERY_STATE_ACTIVE.into(),
            source: DELIVERY_SOURCE_BOT_PUSH.into(),
            sent_at: "2026-12-18T10:01:00Z".into(),
            last_verified_at: Some("2026-12-18T10:01:00Z".into()),
        })
        .unwrap()
        .expect("first delivery inserted");

    // Idempotent DAO call intercepts duplicate active (chat_id, media_asset_id).
    let duplicate = db
        .record_tg_delivery(&NewTgDelivery {
            tweet_id: "20001".into(),
            media_asset_id: Some(asset_id),
            chat_id: "-100999888777".into(),
            message_id: 1002,
            media_group_id: None,
            group_chunk_index: 0,
            is_caption_carrier: false,
            upload_mode: "photo".into(),
            file_unique_id: Some("uniq-b".into()),
            caption_template_ver: Some("v0.5.0-created_at".into()),
            delivery_state: DELIVERY_STATE_ACTIVE.into(),
            source: DELIVERY_SOURCE_BOT_PUSH.into(),
            sent_at: "2026-12-18T10:02:00Z".into(),
            last_verified_at: None,
        })
        .unwrap();
    assert!(
        duplicate.is_none(),
        "DAO must intercept duplicate active asset"
    );

    // Raw SQLite INSERT is also blocked by `idx_tg_active_asset_delivery`.
    let raw_err = db.connection_for_test().execute(
        "INSERT INTO tg_deliveries (
            tweet_id, media_asset_id, chat_id, message_id, upload_mode, delivery_state, source, sent_at
         ) VALUES ('20001', ?1, '-100999888777', 1003, 'photo', 'active', 'bot_push', '2026-12-18T10:03:00Z')",
        [asset_id],
    );
    assert!(
        raw_err.is_err(),
        "partial unique index must reject duplicate active insert"
    );

    // Mark original row `deleted_remote` -> new `active` re-upload must succeed!
    db.update_tg_delivery_state(
        first_id,
        DELIVERY_STATE_DELETED_REMOTE,
        Some("2026-12-18T10:04:00Z"),
    )
    .unwrap();
    let reupload_id = db
        .record_tg_delivery(&NewTgDelivery {
            tweet_id: "20001".into(),
            media_asset_id: Some(asset_id),
            chat_id: "-100999888777".into(),
            message_id: 1005,
            media_group_id: None,
            group_chunk_index: 0,
            is_caption_carrier: true,
            upload_mode: "photo".into(),
            file_unique_id: Some("uniq-c".into()),
            caption_template_ver: Some("v0.5.0-created_at".into()),
            delivery_state: DELIVERY_STATE_ACTIVE.into(),
            source: DELIVERY_SOURCE_BOT_PUSH.into(),
            sent_at: "2026-12-18T10:05:00Z".into(),
            last_verified_at: Some("2026-12-18T10:05:00Z".into()),
        })
        .unwrap()
        .expect("reupload after deleted_remote must succeed");
    assert_ne!(reupload_id, first_id);

    let all = db
        .list_tg_deliveries_for_tweet("20001", Some("-100999888777"))
        .unwrap();
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].delivery_state, DELIVERY_STATE_DELETED_REMOTE);
    assert_eq!(all[1].delivery_state, DELIVERY_STATE_ACTIVE);
}

/// 4. Directory scanner, POSIX normalization, corrupted/missing detection, idempotency.
#[test]
fn v050_asset_scanner_normalizes_windows_paths_detects_states_and_is_idempotent() {
    assert_eq!(
        normalize_rel_path_str(r"Tweets\alice\30001\img_01.jpg").unwrap(),
        "Tweets/alice/30001/img_01.jpg"
    );
    assert_eq!(
        normalize_rel_path_str("./Tweets/alice/30001/img_01.jpg").unwrap(),
        "Tweets/alice/30001/img_01.jpg"
    );
    assert!(normalize_rel_path_str(r"C:\Tweets\alice\img.jpg").is_err());
    assert!(normalize_rel_path_str(r"..\escape\img.jpg").is_err());

    let root = unique_dir("asset-scan");
    let tweet_dir = root.join("Tweets").join("alice").join("30001");
    fs::create_dir_all(&tweet_dir).unwrap();
    // 1: present (non-empty), 2: corrupted (0 bytes), 3: missing (not on disk)
    fs::write(tweet_dir.join("01.jpg"), b"hello-image-bytes").unwrap();
    fs::write(tweet_dir.join("02.mp4"), b"").unwrap();

    let meta = ArchiveMetadata {
        schema_version: 1,
        tweet_id: "30001".into(),
        url: "https://x.com/alice/status/30001".into(),
        tweet_type: "post".into(),
        author: ArchiveAuthor {
            user_id: Some("42".into()),
            username: Some("alice".into()),
            display_name: Some("Alice".into()),
        },
        created_at: Some("2026-12-18T09:00:00Z".into()),
        text: "three media".into(),
        media: vec![
            ArchiveMedia {
                index: 1,
                media_id: Some("m1".into()),
                media_type: "photo".into(),
                file: "01.jpg".into(),
                mime_type: Some("image/jpeg".into()),
                size_bytes: 17,
                sha256: "a".repeat(64),
            },
            ArchiveMedia {
                index: 2,
                media_id: Some("m2".into()),
                media_type: "video".into(),
                file: "02.mp4".into(),
                mime_type: Some("video/mp4".into()),
                size_bytes: 100,
                sha256: "b".repeat(64),
            },
            ArchiveMedia {
                index: 3,
                media_id: Some("m3".into()),
                media_type: "animated_gif".into(),
                file: "03.gif".into(),
                mime_type: Some("image/gif".into()),
                size_bytes: 50,
                sha256: "c".repeat(64),
            },
        ],
        archived_at: "2026-12-18T09:05:00Z".into(),
        reply_to: None,
        quoted_tweet: None,
    };
    fs::write(
        tweet_dir.join("tweet.json"),
        serde_json::to_string_pretty(&meta).unwrap(),
    )
    .unwrap();

    let db = Database::open_in_memory().unwrap();
    db.insert_tweet(
        "30001",
        &meta.url,
        "post",
        &meta.text,
        "2026-12-18T09:05:00Z",
    )
    .unwrap();

    let report = rebuild_media_assets(&db, &root, "2026-12-18T10:00:00Z").unwrap();
    assert_eq!(report.tweets_scanned, 1);
    assert_eq!(report.present_count, 1);
    assert_eq!(report.corrupted_count, 1);
    assert_eq!(report.missing_count, 1);

    let assets = db.list_media_assets_for_tweet("30001").unwrap();
    assert_eq!(assets.len(), 3);
    assert_eq!(assets[0].local_state, LOCAL_STATE_PRESENT);
    assert_eq!(
        assets[0].local_rel_path.as_deref(),
        Some("Tweets/alice/30001/01.jpg")
    );
    assert!(
        assets[0].sha256.is_none(),
        "rebuild must not compute sha256"
    );
    assert_eq!(assets[1].local_state, LOCAL_STATE_CORRUPTED);
    assert_eq!(assets[1].file_size, Some(0));
    assert_eq!(assets[2].local_state, LOCAL_STATE_MISSING);
    assert_eq!(assets[2].media_type, "gif");

    let flags = db.get_tweet_ledger_flags("30001").unwrap().unwrap();
    assert_eq!(flags.expected_media_count, 3);

    // Lazily compute SHA-256 for asset 0, then re-run rebuild_media_assets -> idempotent & preserves sha256!
    let digest = compute_media_asset_sha256_lazy(&db, &root, assets[0].id, "2026-12-18T10:01:00Z")
        .unwrap()
        .expect("computed sha256");
    assert_eq!(digest.len(), 64);

    rebuild_media_assets(&db, &root, "2026-12-18T10:02:00Z").unwrap();
    let after = db.list_media_assets_for_tweet("30001").unwrap();
    assert_eq!(after.len(), 3, "re-scan must not duplicate rows");
    assert_eq!(
        after[0].sha256.as_deref(),
        Some(digest.as_str()),
        "re-scan must preserve existing sha256 when file_size is unchanged"
    );

    let _ = fs::remove_dir_all(root);
}

/// 5. Migration snapshot bidirectional compatibility, secret exclusion, and v99 rejection.
#[test]
fn v050_snapshot_supports_legacy_v04_without_schema_version_v2_cross_dir_and_rejects_v99() {
    let source_root = unique_dir("snap-src");
    let target_root = unique_dir("snap-dst");

    // Seed media on disk under both roots.
    for root in [&source_root, &target_root] {
        let dir = root.join("Tweets").join("alice").join("40001");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("01.jpg"), b"image-content").unwrap();
    }

    // Seed source DB with tweet, tag, rule, media_assets, tg_deliveries, and sensitive secrets in settings_meta.
    let source = Database::open_in_memory().unwrap();
    let uid = source
        .upsert_user("42", Some("alice"), Some("Alice"), "2026-12-18T00:00:00Z")
        .unwrap();
    let trow = source
        .insert_tweet_for_user(
            "40001",
            "https://x.com/alice/status/40001",
            "post",
            "v2 snapshot tweet",
            Some(uid),
            "2026-12-18T00:00:00Z",
        )
        .unwrap();
    let meta = ArchiveMetadata {
        schema_version: 1,
        tweet_id: "40001".into(),
        url: "https://x.com/alice/status/40001".into(),
        tweet_type: "post".into(),
        author: ArchiveAuthor {
            user_id: Some("42".into()),
            username: Some("alice".into()),
            display_name: Some("Alice".into()),
        },
        created_at: Some("2026-12-18T00:00:00Z".into()),
        text: "v2 snapshot tweet".into(),
        media: vec![ArchiveMedia {
            index: 1,
            media_id: Some("m1".into()),
            media_type: "photo".into(),
            file: "01.jpg".into(),
            mime_type: Some("image/jpeg".into()),
            size_bytes: 13,
            sha256: "d".repeat(64),
        }],
        archived_at: "2026-12-18T00:00:00Z".into(),
        reply_to: None,
        quoted_tweet: None,
    };
    source
        .update_tweet_metadata(trow, &meta, r"Tweets\alice\40001")
        .unwrap();
    source
        .insert_media(trow, &meta.media[0], "2026-12-18T00:00:00Z")
        .unwrap();
    source
        .add_tweet_tag_by_id("40001", "v050-tag", "2026-12-18T00:00:00Z")
        .unwrap();
    source
        .add_auto_tag_rule("username", "alice", "fav", "2026-12-18T00:00:00Z")
        .unwrap();

    // Inject forbidden secrets directly into settings_meta to prove they are NEVER exported.
    source
        .execute_batch(
            "INSERT INTO settings_meta (key, value_json, updated_at) VALUES
             ('telegram.bot_token', '\"123456:SECRET_BOT_TOKEN\"', '2026-12-18T00:00:00Z'),
             ('telegram.api_hash', '\"SECRET_API_HASH_XYZ\"', '2026-12-18T00:00:00Z'),
             ('telegram.mtproto_session', '\"user.session:SECRET_SESSION\"', '2026-12-18T00:00:00Z');",
        )
        .unwrap();

    let asset_id = source
        .upsert_media_asset(&UpsertMediaAsset {
            tweet_id: "40001".into(),
            media_index: 1,
            media_type: "photo".into(),
            source_url: None,
            local_rel_path: Some(r"Tweets\alice\40001\01.jpg".into()),
            file_size: Some(13),
            sha256: None,
            width: None,
            height: None,
            duration_ms: None,
            local_state: LOCAL_STATE_PRESENT.into(),
            now: "2026-12-18T00:00:00Z".into(),
        })
        .unwrap();
    source
        .record_tg_delivery(&NewTgDelivery {
            tweet_id: "40001".into(),
            media_asset_id: Some(asset_id),
            chat_id: "-100123456".into(),
            message_id: 9001,
            media_group_id: None,
            group_chunk_index: 0,
            is_caption_carrier: true,
            upload_mode: "photo".into(),
            file_unique_id: Some("uniq-9001".into()),
            caption_template_ver: Some("v0.5.0-created_at".into()),
            delivery_state: DELIVERY_STATE_ACTIVE.into(),
            source: DELIVERY_SOURCE_BOT_PUSH.into(),
            sent_at: "2026-12-18T00:01:00Z".into(),
            last_verified_at: Some("2026-12-18T00:01:00Z".into()),
        })
        .unwrap();

    let settings = MigrationSettings {
        proxy: MigrationProxySettings {
            proxy_mode: "manual".into(),
            proxy: sanitize_proxy_for_migration(Some(
                "http://user:TOP_SECRET_PROXY@127.0.0.1:7890",
            )),
        },
        telegram: MigrationTelegramSettings {
            enabled: true,
            chat_id: "-100123456".into(),
            ..MigrationTelegramSettings::default()
        },
        ..MigrationSettings::default()
    };

    // Export schema_version: 2 snapshot & verify manifest.json + zero secret leakage.
    let payload = source.export_migration_payload(settings).unwrap();
    let envelope =
        build_migration_snapshot_envelope("0.5.0", "2026-12-18T01:00:00Z", payload).unwrap();
    assert_eq!(envelope.schema_version, ARCHIVE_MIGRATION_SCHEMA_VERSION);
    assert_eq!(
        envelope.min_compatible_app,
        ARCHIVE_MIGRATION_MIN_COMPATIBLE_APP
    );
    assert!(envelope.root_path_normalized);
    assert!(
        envelope
            .included_tables
            .contains(&"media_assets".to_owned())
    );
    assert!(
        envelope
            .included_tables
            .contains(&"tg_deliveries".to_owned())
    );
    assert!(
        envelope
            .included_tables
            .contains(&"reconcile_runs".to_owned())
    );

    write_migration_snapshot_atomic(&source_root, &envelope).unwrap();

    let raw_snap = fs::read_to_string(
        source_root
            .join(ARCHIVE_MIGRATION_DIR)
            .join(ARCHIVE_MIGRATION_FILE),
    )
    .unwrap();
    let raw_manifest = fs::read_to_string(
        source_root
            .join(ARCHIVE_MIGRATION_DIR)
            .join(ARCHIVE_MIGRATION_MANIFEST_FILE),
    )
    .unwrap();
    for (label, sentinel) in [
        ("bot_token", "SECRET_BOT_TOKEN"),
        ("api_hash", "SECRET_API_HASH_XYZ"),
        ("session", "SECRET_SESSION"),
        ("proxy_password", "TOP_SECRET_PROXY"),
    ] {
        assert!(!raw_snap.contains(sentinel), "snapshot leaked {label}");
        assert!(!raw_manifest.contains(sentinel), "manifest leaked {label}");
    }
    let manifest: MigrationManifest = serde_json::from_str(&raw_manifest).unwrap();
    assert_eq!(manifest.schema_version, 2);
    assert!(manifest.excluded_secrets.contains(&"bot_token".to_owned()));
    assert!(manifest.excluded_secrets.contains(&"api_hash".to_owned()));
    assert!(manifest.excluded_secrets.contains(&"*.session".to_owned()));

    // Cross-directory restore into a brand-new DB pointing at `target_root`.
    let (loaded, _) = read_and_verify_migration_snapshot(&source_root)
        .unwrap()
        .expect("v2 snapshot");
    let target_v2 = Database::open_in_memory().unwrap();
    let report = target_v2
        .import_migration_snapshot_with_archive_root(&loaded, &target_root, "2026-12-18T02:00:00Z")
        .unwrap();
    assert_eq!(report.tweets_imported, 1);
    assert_eq!(report.media_assets_imported, 1);
    assert_eq!(report.tg_deliveries_imported, 1);
    let restored_assets = target_v2.list_media_assets_for_tweet("40001").unwrap();
    assert_eq!(
        restored_assets[0].local_rel_path.as_deref(),
        Some("Tweets/alice/40001/01.jpg")
    );
    assert_eq!(restored_assets[0].local_state, LOCAL_STATE_PRESENT);
    let restored_deliveries = target_v2
        .list_tg_deliveries_for_tweet("40001", Some("-100123456"))
        .unwrap();
    assert_eq!(restored_deliveries.len(), 1);
    assert_eq!(restored_deliveries[0].message_id, 9001);
    assert_eq!(
        restored_deliveries[0].media_asset_id,
        Some(restored_assets[0].id)
    );

    // Legacy v0.4.x snapshot WITHOUT `schema_version` field -> V04ToV05SnapshotAdapter!
    let legacy_root = unique_dir("snap-legacy-v04");
    let legacy_tweet_dir = legacy_root.join("Tweets").join("alice").join("40001");
    fs::create_dir_all(&legacy_tweet_dir).unwrap();
    fs::write(legacy_tweet_dir.join("01.jpg"), b"legacy-media-bytes").unwrap();

    let mut legacy_payload = loaded.payload.clone();
    legacy_payload.media_assets.clear();
    legacy_payload.tg_deliveries.clear();
    legacy_payload.reconcile_runs.clear();
    legacy_payload
        .telegram_deliveries
        .push(xarchive_core::MigrationTelegramDeliveryRecord {
            tweet_id: "40001".into(),
            bot_identity: "telegram-bot:42".into(),
            chat_id: "-100123456".into(),
            message_thread_id: None,
            idempotency_key: "tweet-40001:media:0".into(),
            request_fingerprint: "fp-40001".into(),
            message_kind: "photo".into(),
            telegram_message_id: Some("7777".into()),
            results_json: None,
            sent_at: "2026-12-10T00:00:00Z".into(),
        });
    let legacy_sha = compute_migration_payload_sha256(&legacy_payload).unwrap();
    // Deliberately omit `schema_version` from JSON!
    let legacy_json = serde_json::json!({
        "app_version": "0.4.2",
        "exported_at": "2026-12-10T00:00:00Z",
        "snapshot_id": "mig-legacy-v04",
        "content_sha256": legacy_sha,
        "payload": legacy_payload,
    });
    let legacy_mig_dir = legacy_root.join(ARCHIVE_MIGRATION_DIR);
    fs::create_dir_all(&legacy_mig_dir).unwrap();
    fs::write(
        legacy_mig_dir.join(ARCHIVE_MIGRATION_FILE),
        serde_json::to_vec_pretty(&legacy_json).unwrap(),
    )
    .unwrap();

    let (loaded_legacy, _) = read_and_verify_migration_snapshot(&legacy_root)
        .unwrap()
        .expect("legacy snapshot parsed");
    assert_eq!(loaded_legacy.schema_version, 1);

    let target_legacy = Database::open_in_memory().unwrap();
    let legacy_report = target_legacy
        .import_migration_snapshot_with_archive_root(
            &loaded_legacy,
            &legacy_root,
            "2026-12-18T03:00:00Z",
        )
        .unwrap();
    assert_eq!(legacy_report.tweets_imported, 1);
    assert_eq!(legacy_report.legacy_tg_flagged, 1);
    let legacy_flags = target_legacy
        .get_tweet_ledger_flags("40001")
        .unwrap()
        .unwrap();
    assert!(legacy_flags.legacy_unverified_tg);
    assert_eq!(legacy_flags.expected_media_count, 1);
    assert!(
        target_legacy
            .list_tg_deliveries_for_tweet("40001", None)
            .unwrap()
            .is_empty(),
        "v0.4 adapter must not fabricate message_id=0 rows"
    );
    let rebuilt_assets = target_legacy.list_media_assets_for_tweet("40001").unwrap();
    assert_eq!(rebuilt_assets.len(), 1);
    assert_eq!(rebuilt_assets[0].local_state, LOCAL_STATE_PRESENT);

    // Future unknown `schema_version: 99` must be safely rejected without touching DB.
    let future_root = unique_dir("snap-v99");
    let future_mig_dir = future_root.join(ARCHIVE_MIGRATION_DIR);
    fs::create_dir_all(&future_mig_dir).unwrap();
    let future_json = serde_json::json!({
        "schema_version": 99,
        "app_version": "9.9.0",
        "exported_at": "2030-01-01T00:00:00Z",
        "snapshot_id": "mig-future-99",
        "content_sha256": legacy_sha,
        "payload": legacy_payload,
    });
    fs::write(
        future_mig_dir.join(ARCHIVE_MIGRATION_FILE),
        serde_json::to_vec_pretty(&future_json).unwrap(),
    )
    .unwrap();
    let err = read_and_verify_migration_snapshot(&future_root)
        .expect_err("schema_version 99 must be rejected");
    assert!(
        err.to_string().contains("99"),
        "expected version error message, got: {err}"
    );
    let mut future_env = loaded.clone();
    future_env.schema_version = 99;
    assert!(
        target_v2
            .import_migration_snapshot(&future_env, "2026-12-18T04:00:00Z")
            .is_err()
    );
    // Existing DB remains intact.
    assert_eq!(
        target_v2
            .list_tg_deliveries_for_tweet("40001", Some("-100123456"))
            .unwrap()
            .len(),
        1
    );

    let _ = fs::remove_dir_all(source_root);
    let _ = fs::remove_dir_all(target_root);
    let _ = fs::remove_dir_all(legacy_root);
    let _ = fs::remove_dir_all(future_root);
}

#[test]
fn migration_snapshot_roundtrips_watch_targets_with_anti_storm_stagger_and_watermark_merge() {
    let source = Database::open_in_memory().unwrap();
    let source_root = unique_dir("watch-snap-src");

    // Seed two watch targets (one enabled with browser/profile & failure state, one disabled) + watch_runs.
    let alice = source
        .upsert_watch_target(
            &UpsertWatchTarget {
                id: None,
                source_type: None,
                source_key: None,
                username: "alice".into(),
                profile_url: "https://x.com/alice".into(),
                enabled: true,
                interval_minutes: 30,
                include_reposts: true,
                include_without_media: false,
                media_kind: Some("media".into()),
                tags: vec!["art".into()],
                browser: Some("chrome".into()),
                profile: Some("SECRET_PROFILE_DIR".into()),
                next_run_at: Some("2026-12-20T00:00:00Z".into()),
            },
            "2026-12-20T00:00:00Z",
        )
        .unwrap();
    source
        .apply_watch_target_run_update(
            &alice.id,
            &WatchTargetRunUpdate::Succeeded {
                last_checked_at: "2026-12-21T10:00:00Z".into(),
                latest_tweet_id: Some("1000000000000000000".into()),
                next_run_at: "2026-12-21T10:30:00Z".into(),
                new_enqueued_count: 3,
                batch_id: Some("watch-alice-1".into()),
                stop_reason: None,
                backfill_mode: None,
                updated_at: "2026-12-21T10:00:05Z".into(),
            },
        )
        .unwrap();
    source
        .record_watch_run(&NewWatchRun {
            target_id: alice.id.clone(),
            batch_id: Some("watch-alice-1".into()),
            trigger_kind: "scheduled".into(),
            status: "FAILED".into(),
            discovered_count: 0,
            new_enqueued_count: 0,
            created_count: 0,
            reused_count: 0,
            skipped_count: 0,
            stop_reason: Some("AUTH_REQUIRED".into()),
            raw_records: None,
            parsed_records: None,
            rejected_records: None,
            filtered_records: None,
            error_code: Some("AUTH_REQUIRED".into()),
            error_message: Some("SECRET_RUN_DIAGNOSTIC".into()),
            started_at: "2026-12-21T10:00:00Z".into(),
            finished_at: "2026-12-21T10:00:01Z".into(),
        })
        .unwrap();

    source
        .upsert_watch_target(
            &UpsertWatchTarget {
                id: None,
                source_type: None,
                source_key: None,
                username: "bob".into(),
                profile_url: "https://x.com/bob".into(),
                enabled: true,
                interval_minutes: 60,
                include_reposts: false,
                include_without_media: true,
                media_kind: None,
                tags: vec![],
                browser: None,
                profile: None,
                next_run_at: None,
            },
            "2026-12-20T00:00:00Z",
        )
        .unwrap();

    let settings = MigrationSettings {
        watch: Some(serde_json::json!({
            "enabled": true,
            "default_interval_minutes": 45,
            "startup_delay_seconds": 120
        })),
        ..MigrationSettings::default()
    };
    let payload = source.export_migration_payload(settings).unwrap();
    assert_eq!(payload.watch_targets.len(), 2);
    assert!(
        payload
            .watch_targets
            .iter()
            .all(|t| t.source_type == "account" && t.source_key == t.username)
    );

    let envelope =
        build_migration_snapshot_envelope("0.6.1", "2026-12-26T00:00:00Z", payload).unwrap();
    assert!(
        envelope
            .included_tables
            .contains(&"watch_targets".to_owned())
    );
    write_migration_snapshot_atomic(&source_root, &envelope).unwrap();

    // Verify no browser/profile/run-history/secrets leaked into snapshot JSON.
    let raw_snap = fs::read_to_string(
        source_root
            .join(ARCHIVE_MIGRATION_DIR)
            .join(ARCHIVE_MIGRATION_FILE),
    )
    .unwrap();
    assert!(!raw_snap.contains("SECRET_PROFILE_DIR"));
    assert!(!raw_snap.contains("SECRET_RUN_DIAGNOSTIC"));
    assert!(!raw_snap.contains("watch-alice-1"));

    // 1. Fresh DB import: anti-storm stagger (120s, then 180s) + clean failure state.
    let fresh = Database::open_in_memory().unwrap();
    let report = fresh
        .import_migration_snapshot(&envelope, "2026-12-26T10:00:00Z")
        .unwrap();
    assert_eq!(report.watch_targets_imported, 2);
    let imported = fresh.list_watch_targets().unwrap();
    assert_eq!(imported.len(), 2);
    let mut next_runs: Vec<String> = imported
        .iter()
        .filter_map(|t| t.next_run_at.clone())
        .collect();
    next_runs.sort();
    assert_eq!(
        next_runs,
        vec![
            "2026-12-26T10:02:00Z".to_owned(),
            "2026-12-26T10:03:00Z".to_owned(),
        ]
    );
    for t in &imported {
        assert_eq!(t.consecutive_failures, 0);
        assert!(t.paused_reason.is_none());
        assert!(t.browser.is_none());
        assert!(t.profile.is_none());
    }
    // Idempotent re-import returns already_imported = true.
    let second = fresh
        .import_migration_snapshot(&envelope, "2026-12-26T10:05:00Z")
        .unwrap();
    assert!(second.already_imported);
    assert_eq!(second.watch_targets_imported, 0);

    // 2. Non-empty DB merge: preserves locally disabled target and merges watermarks (u64 max).
    let existing_db = Database::open_in_memory().unwrap();
    let local_alice = existing_db
        .upsert_watch_target(
            &UpsertWatchTarget {
                id: None,
                source_type: None,
                source_key: None,
                username: "alice".into(),
                profile_url: "https://x.com/alice".into(),
                enabled: false,
                interval_minutes: 90,
                include_reposts: false,
                include_without_media: false,
                media_kind: None,
                tags: vec![],
                browser: None,
                profile: None,
                next_run_at: None,
            },
            "2026-12-20T00:00:00Z",
        )
        .unwrap();
    existing_db
        .apply_watch_target_run_update(
            &local_alice.id,
            &WatchTargetRunUpdate::Succeeded {
                last_checked_at: "2026-12-20T08:00:00Z".into(),
                latest_tweet_id: Some("999999999999999999".into()),
                next_run_at: "2026-12-20T09:30:00Z".into(),
                new_enqueued_count: 1,
                batch_id: None,
                stop_reason: None,
                backfill_mode: None,
                updated_at: "2026-12-20T08:00:01Z".into(),
            },
        )
        .unwrap();
    let merge_report = existing_db
        .import_migration_snapshot(&envelope, "2026-12-26T10:00:00Z")
        .unwrap();
    // Only `bob` was newly inserted; `alice` merged in place.
    assert_eq!(merge_report.watch_targets_imported, 1);
    let merged_alice = existing_db
        .get_watch_target_by_username("alice")
        .unwrap()
        .unwrap();
    assert!(
        !merged_alice.enabled,
        "local disabled state must be preserved"
    );
    assert_eq!(
        merged_alice.last_seen_tweet_id.as_deref(),
        Some("1000000000000000000"),
        "u64 comparison must pick 1000000000000000000 > 999999999999999999"
    );
    assert_eq!(
        merged_alice.last_checked_at.as_deref(),
        Some("2026-12-21T10:00:00Z")
    );

    // 3. Legacy v2 snapshot without `watch` / `watch_targets` imports cleanly.
    let mut legacy_v2_payload = envelope.payload.clone();
    legacy_v2_payload.settings.watch = None;
    legacy_v2_payload.watch_targets.clear();
    let legacy_v2_env =
        build_migration_snapshot_envelope("0.5.0", "2026-12-18T00:00:00Z", legacy_v2_payload)
            .unwrap();
    let legacy_target = Database::open_in_memory().unwrap();
    let legacy_report = legacy_target
        .import_migration_snapshot(&legacy_v2_env, "2026-12-26T10:00:00Z")
        .unwrap();
    assert_eq!(legacy_report.watch_targets_imported, 0);

    let _ = fs::remove_dir_all(source_root);
}
