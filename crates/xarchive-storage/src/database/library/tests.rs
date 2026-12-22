use super::*;
use crate::Database;

mod telegram_filter_tests {
    use super::*;

    fn seed_archived_tweet(db: &Database, tweet_id: &str, dir: &str) -> i64 {
        db.connection
            .execute(
                "INSERT INTO tweets (
                    tweet_id, canonical_url, tweet_type, archived_at, archive_directory, created_at, updated_at
                 ) VALUES (?1, ?2, 'tweet', '2026-10-01T00:00:00Z', ?3, '2026-10-01T00:00:00Z', '2026-10-01T00:00:00Z')",
                rusqlite::params![tweet_id, format!("https://x.com/u/status/{tweet_id}"), dir],
            )
            .expect("insert tweet");
        db.connection.last_insert_rowid()
    }

    fn seed_outbox(
        db: &Database,
        bot: &str,
        chat: &str,
        tweet_row_id: i64,
        key: &str,
        state: &str,
        msg_id: Option<&str>,
    ) {
        db.connection
            .execute(
                "INSERT INTO telegram_outbox (
                    bot_identity, target_scope, chat_id, idempotency_key, request_fingerprint, message_kind,
                    tweet_id, state, telegram_message_id, created_at, updated_at
                 ) VALUES (?1, 'chat', ?2, ?3, 'fp', 'text', ?4, ?5, ?6, '2026-10-01T00:00:00Z', '2026-10-01T00:00:00Z')",
                rusqlite::params![bot, chat, key, tweet_row_id, state, msg_id],
            )
            .expect("insert outbox");
    }

    #[test]
    fn library_filters_unsent_sent_and_failed_or_unknown() {
        let db = Database::open_in_memory().expect("db");
        let t1 = seed_archived_tweet(&db, "1001", "a/1001");
        let t2 = seed_archived_tweet(&db, "1002", "a/1002");
        let t3 = seed_archived_tweet(&db, "1003", "a/1003");
        let _t4 = seed_archived_tweet(&db, "1004", "a/1004");

        seed_outbox(&db, "botA", "-100", t1, "k1", "SENT", Some("55"));
        seed_outbox(&db, "botA", "-100", t2, "k2", "QUEUED", None);
        seed_outbox(&db, "botA", "-100", t3, "k3", "UNKNOWN", None);

        let unsent = db
            .query_archived_library(&ArchivedLibraryFilter {
                telegram_status: Some(TelegramLibraryFilter::Unsent),
                telegram_bot_identity: Some("botA".to_owned()),
                telegram_chat_id: Some("-100".to_owned()),
                limit: 20,
                ..Default::default()
            })
            .expect("unsent query");
        assert_eq!(unsent.telegram_unsent_count, 2); // t3 (UNKNOWN) + t4 (no row)
        assert_eq!(unsent.total, 2);

        let sent = db
            .query_archived_library(&ArchivedLibraryFilter {
                telegram_status: Some(TelegramLibraryFilter::Sent),
                telegram_bot_identity: Some("botA".to_owned()),
                telegram_chat_id: Some("-100".to_owned()),
                limit: 20,
                ..Default::default()
            })
            .expect("sent query");
        assert_eq!(sent.total, 1);
        assert_eq!(sent.items[0].tweet_id, "1001");
        assert_eq!(
            sent.items[0].telegram_delivery_state.as_deref(),
            Some("sent")
        );
        assert_eq!(sent.items[0].telegram_message_id.as_deref(), Some("55"));

        assert!(
            db.all_outbox_entries_confirmed_for_tweet("botA", "-100", t1)
                .unwrap()
        );
        assert!(
            !db.all_outbox_entries_confirmed_for_tweet("botA", "-100", t3)
                .unwrap()
        );
        assert!(
            db.mark_tweet_local_media_purged(t1, "2026-10-02T00:00:00Z")
                .unwrap()
        );
        let detail = db.get_archived_tweet_detail("1001").unwrap().unwrap();
        assert_eq!(
            detail.card.local_media_purged_at.as_deref(),
            Some("2026-10-02T00:00:00Z")
        );
    }
}

#[test]
fn queries_archived_library_with_filters_and_pagination() {
    let db = Database::open_in_memory().expect("open in-memory db");
    let alice = db
        .upsert_user(
            "100",
            Some("alice"),
            Some("Alice Art"),
            "2026-12-10T09:00:00Z",
        )
        .expect("upsert alice");
    let bob = db
        .upsert_user(
            "200",
            Some("bob"),
            Some("Bob Video"),
            "2026-12-10T09:00:00Z",
        )
        .expect("upsert bob");

    let t1 = db
        .insert_tweet_for_user(
            "1001",
            "https://x.com/alice/status/1001",
            "post",
            "Sunset illustration",
            Some(alice),
            "2026-12-10T09:30:00Z",
        )
        .expect("insert t1");
    db.connection
            .execute(
                "UPDATE tweets SET archive_directory = 'alice/1001', archived_at = '2026-12-10T10:00:00Z' WHERE id = ?1",
                [t1],
            )
            .expect("mark t1 archived");
    db.connection
            .execute(
                "INSERT INTO media (tweet_id, media_index, media_type, relative_path, mime_type, size_bytes, created_at, updated_at) VALUES (?1, 1, 'photo', '01.jpg', 'image/jpeg', 1024, '2026-12-10T10:00:00Z', '2026-12-10T10:00:00Z')",
                [t1],
            )
            .expect("insert m1");

    let t2 = db
        .insert_tweet_for_user(
            "1002",
            "https://x.com/bob/status/1002",
            "post",
            "Launch clip",
            Some(bob),
            "2026-12-10T10:30:00Z",
        )
        .expect("insert t2");
    db.connection
            .execute(
                "UPDATE tweets SET archive_directory = 'bob/1002', archived_at = '2026-12-10T11:00:00Z' WHERE id = ?1",
                [t2],
            )
            .expect("mark t2 archived");
    db.connection
            .execute(
                "INSERT INTO media (tweet_id, media_index, media_type, relative_path, mime_type, size_bytes, created_at, updated_at) VALUES (?1, 1, 'video', '01.mp4', 'video/mp4', 4096, '2026-12-10T11:00:00Z', '2026-12-10T11:00:00Z')",
                [t2],
            )
            .expect("insert m2");

    let all = db
        .query_archived_library(&ArchivedLibraryFilter {
            limit: 20,
            ..Default::default()
        })
        .expect("query all");
    assert_eq!(all.total, 2);
    assert_eq!(all.items[0].tweet_id, "1002");
    assert_eq!(all.items[1].tweet_id, "1001");
    assert_eq!(
        all.items[1].preview_relative_path.as_deref(),
        Some("01.jpg")
    );

    let images_only = db
        .query_archived_library(&ArchivedLibraryFilter {
            media_kind: Some("image".to_owned()),
            limit: 20,
            ..Default::default()
        })
        .expect("query images");
    assert_eq!(images_only.total, 1);
    assert_eq!(images_only.items[0].tweet_id, "1001");

    let keyword = db
        .query_archived_library(&ArchivedLibraryFilter {
            query: Some("launch".to_owned()),
            limit: 20,
            ..Default::default()
        })
        .expect("query keyword");
    assert_eq!(keyword.total, 1);
    assert_eq!(keyword.items[0].tweet_id, "1002");
}

#[test]
fn library_treats_active_tg_deliveries_as_sent_and_excludes_from_unsent() {
    use crate::NewTgDelivery;
    use rusqlite::params;
    let db = Database::open_in_memory().expect("db");
    for (id, dir) in [("3001", "u/3001"), ("3002", "u/3002"), ("3003", "u/3003")] {
        db.connection
                .execute(
                    "INSERT INTO tweets (
                        tweet_id, canonical_url, tweet_type, archived_at, archive_directory, created_at, updated_at
                    ) VALUES (?1, ?2, 'post', '2026-12-10T10:00:00Z', ?3, '2026-12-10T10:00:00Z', '2026-12-10T10:00:00Z')",
                    params![id, format!("https://x.com/u/status/{id}"), dir],
                )
                .expect("insert tweet");
    }
    // 3001: backfilled active delivery in tg_deliveries (no telegram_outbox row)
    db.record_tg_delivery(&NewTgDelivery {
        tweet_id: "3001".into(),
        media_asset_id: None,
        chat_id: "-100999".into(),
        message_id: 8801,
        media_group_id: None,
        group_chunk_index: 0,
        is_caption_carrier: true,
        upload_mode: "photo".into(),
        file_unique_id: None,
        caption_template_ver: None,
        delivery_state: "active".into(),
        source: "reconcile_import".into(),
        sent_at: "2026-12-10T10:05:00Z".into(),
        last_verified_at: Some("2026-12-10T10:05:00Z".into()),
    })
    .expect("record active delivery");
    // 3002: remote-deleted delivery must still be counted as unsent
    db.record_tg_delivery(&NewTgDelivery {
        tweet_id: "3002".into(),
        media_asset_id: None,
        chat_id: "-100999".into(),
        message_id: 8802,
        media_group_id: None,
        group_chunk_index: 0,
        is_caption_carrier: true,
        upload_mode: "photo".into(),
        file_unique_id: None,
        caption_template_ver: None,
        delivery_state: "deleted_remote".into(),
        source: "reconcile_import".into(),
        sent_at: "2026-12-10T10:05:00Z".into(),
        last_verified_at: Some("2026-12-10T10:05:00Z".into()),
    })
    .expect("record deleted delivery");

    let unsent = db
        .query_archived_library(&ArchivedLibraryFilter {
            telegram_status: Some(TelegramLibraryFilter::Unsent),
            telegram_chat_id: Some("-100999".into()),
            limit: 20,
            ..Default::default()
        })
        .expect("unsent query");
    assert_eq!(unsent.telegram_unsent_count, 2);
    assert_eq!(unsent.total, 2);
    assert!(unsent.items.iter().all(|c| c.tweet_id != "3001"));

    let sent = db
        .query_archived_library(&ArchivedLibraryFilter {
            telegram_status: Some(TelegramLibraryFilter::Sent),
            telegram_chat_id: Some("-100999".into()),
            limit: 20,
            ..Default::default()
        })
        .expect("sent query");
    assert_eq!(sent.total, 1);
    assert_eq!(sent.items[0].tweet_id, "3001");
    assert_eq!(
        sent.items[0].telegram_delivery_state.as_deref(),
        Some("sent")
    );
    assert_eq!(sent.items[0].telegram_message_id.as_deref(), Some("8801"));

    let unsent_ids = db
        .list_unsent_archived_tweet_ids(None, Some("-100999"), 20)
        .expect("unsent ids");
    assert_eq!(unsent_ids.len(), 2);
    assert!(!unsent_ids.contains(&"3001".to_owned()));
}

#[test]
fn fts5_migration_backfill_triggers_and_multilingual_search() {
    use rusqlite::Connection;

    // Upgrade a pre-0025 DB containing an archived tweet.
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             CREATE TABLE schema_migrations (version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL);",
        )
        .unwrap();
    for (idx, sql) in crate::connection::MIGRATIONS.iter().take(24).enumerate() {
        let ver = (idx + 1) as i64;
        conn.execute_batch(sql).unwrap();
        conn.execute(
                "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, '2026-12-01T00:00:00Z')",
                [ver],
            )
            .unwrap();
    }
    conn.execute_batch(
            "INSERT INTO users (id, x_user_id, stable_directory_name, first_seen_at, last_seen_at, created_at, updated_at)
             VALUES (1, '10', 'alice', 'now', 'now', 'now', 'now');
             INSERT INTO user_names (user_id, username, display_name, source, observed_at)
             VALUES (1, 'alice_dev', 'Alice 航天', 'profile', 'now');
             INSERT INTO tweets (id, tweet_id, user_id, canonical_url, tweet_type, text, archive_directory, archived_at, created_at, updated_at)
             VALUES (1, '100', 1, 'https://x.com/alice/status/100', 'post', 'Starship 星舰发射 ロケット発射 AI \"a:b* (c)\"', 'alice/100', '2026-12-01T00:00:00Z', 'now', 'now');",
        )
        .unwrap();

    let prepared = crate::connection::prepare(conn).unwrap();
    let db = Database {
        connection: prepared,
    };

    let search = |q: &str| {
        db.query_archived_library(&ArchivedLibraryFilter {
            query: Some(q.to_owned()),
            limit: 20,
            ..Default::default()
        })
        .expect("query")
        .total
    };

    // Backfilled English, Chinese, Japanese, short-term LIKE fallback, and special chars.
    assert_eq!(search("Starship"), 1);
    assert_eq!(search("星舰发射"), 1);
    assert_eq!(search("ロケット発射"), 1);
    assert_eq!(search("AI"), 1);
    assert_eq!(search("火箭"), 0);
    assert_eq!(search("\"a:b* (c)\""), 1);

    // Tag attach & rename trigger sync into tweets_fts.
    let tag_id = db.upsert_tag("航天科技", "now").unwrap();
    db.attach_tag(1, tag_id).unwrap();
    assert_eq!(search("航天科技"), 1);
    db.connection
        .execute("UPDATE tags SET name = '深空探测' WHERE id = ?1", [tag_id])
        .unwrap();
    assert_eq!(search("深空探测"), 1);

    // New tweet replying to tweet 100 inherits reply text into FTS5.
    let t2 = db
        .insert_tweet_for_user(
            "200",
            "https://x.com/alice/status/200",
            "reply",
            "follow up",
            Some(1),
            "now",
        )
        .unwrap();
    db.connection
            .execute(
                "UPDATE tweets SET archive_directory = 'alice/200', archived_at = '2026-12-02T00:00:00Z', reply_to_tweet_id = '100' WHERE id = ?1",
                [t2],
            )
            .unwrap();
    assert_eq!(search("Starship"), 2);

    // DELETE trigger removes from tweets_fts.
    db.connection
        .execute("DELETE FROM tweets WHERE id = ?1", [t2])
        .unwrap();
    assert_eq!(search("Starship"), 1);
}

#[test]
fn storage_stats_and_purge_candidates_protect_unconfirmed_and_recent_tweets() {
    let db = Database::open_in_memory().unwrap();
    let u1 = db
        .upsert_user("1", Some("alice"), Some("Alice"), "now")
        .unwrap();

    let make_tweet = |tid: &str, size: i64| {
        let row = db
            .insert_tweet_for_user(
                tid,
                &format!("https://x.com/alice/status/{tid}"),
                "post",
                tid,
                Some(u1),
                "2026-10-01T00:00:00Z",
            )
            .unwrap();
        db.connection
                .execute(
                    "UPDATE tweets SET archive_directory = ?1, archived_at = '2026-10-01T00:00:00Z' WHERE id = ?2",
                    rusqlite::params![format!("alice/{tid}"), row],
                )
                .unwrap();
        db.connection
                .execute(
                    "INSERT INTO media (tweet_id, media_index, media_type, relative_path, size_bytes, created_at, updated_at)
                     VALUES (?1, 1, 'photo', ?2, ?3, 'now', 'now')",
                    rusqlite::params![row, format!("alice/{tid}/01.jpg"), size],
                )
                .unwrap();
        row
    };

    // t1: confirmed via tg_deliveries, old enough -> PURGEABLE
    let _t1 = make_tweet("101", 1000);
    db.record_tg_delivery(&crate::NewTgDelivery {
        tweet_id: "101".into(),
        media_asset_id: None,
        chat_id: "-1001".into(),
        message_id: 1,
        media_group_id: None,
        group_chunk_index: 0,
        is_caption_carrier: true,
        upload_mode: "photo".into(),
        file_unique_id: None,
        caption_template_ver: None,
        delivery_state: crate::DELIVERY_STATE_ACTIVE.into(),
        source: crate::DELIVERY_SOURCE_BOT_PUSH.into(),
        sent_at: "2026-10-05T00:00:00Z".into(),
        last_verified_at: None,
    })
    .unwrap();

    // t2: confirmed via tg_deliveries, but too recent -> PROTECTED
    let _t2 = make_tweet("102", 2000);
    db.record_tg_delivery(&crate::NewTgDelivery {
        tweet_id: "102".into(),
        media_asset_id: None,
        chat_id: "-1001".into(),
        message_id: 2,
        media_group_id: None,
        group_chunk_index: 0,
        is_caption_carrier: true,
        upload_mode: "photo".into(),
        file_unique_id: None,
        caption_template_ver: None,
        delivery_state: crate::DELIVERY_STATE_ACTIVE.into(),
        source: crate::DELIVERY_SOURCE_BOT_PUSH.into(),
        sent_at: "2026-12-15T00:00:00Z".into(),
        last_verified_at: None,
    })
    .unwrap();

    // t3: unsent -> PROTECTED
    let _t3 = make_tweet("103", 3000);

    // t4: RETRY_WAIT outbox row -> PROTECTED
    let t4 = make_tweet("104", 4000);
    db.connection
            .execute(
                "INSERT INTO telegram_outbox (bot_identity, target_scope, chat_id, idempotency_key, request_fingerprint, message_kind, config_version, plan_version, plan_order, tweet_id, state, attempt_count, request_started, created_at, updated_at)
                 VALUES ('bot1', '-1001:none', '-1001', 'k4', 'f4', 'media', 1, 3, 0, ?1, 'RETRY_WAIT', 1, 0, '2026-10-01T00:00:00Z', '2026-10-01T00:00:00Z')",
                [t4],
            )
            .unwrap();

    // t5: legacy_unverified_tg = 1 without tg_deliveries -> PROTECTED
    let t5 = make_tweet("105", 5000);
    db.connection
        .execute(
            "UPDATE tweets SET legacy_unverified_tg = 1 WHERE id = ?1",
            [t5],
        )
        .unwrap();

    let stats = db.library_storage_stats().unwrap();
    assert_eq!(stats.total_tweets, 5);
    assert_eq!(stats.sent_unpurged_tweets, 2);
    assert_eq!(stats.pending_tweets, 1);
    assert_eq!(stats.total_bytes, 15_000);
    assert_eq!(stats.by_author.len(), 1);

    let purgeable = db
        .list_purgeable_confirmed_tweets("2026-11-21T00:00:00Z")
        .unwrap();
    assert_eq!(purgeable.len(), 1);
    assert_eq!(purgeable[0].tweet_id, "101");
}
