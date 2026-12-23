use super::resolve_archive_subdir;
use std::path::Path;

#[test]
fn rejects_parent_traversal_and_absolute_paths() {
    let root = Path::new("archive_root");
    assert!(resolve_archive_subdir(root, "../secret").is_err());
    assert!(resolve_archive_subdir(root, "alice/../../secret").is_err());
    assert!(resolve_archive_subdir(root, "").is_err());
    let ok = resolve_archive_subdir(root, "alice/2026-12-10_1001").expect("valid subdir");
    assert_eq!(ok, root.join("alice/2026-12-10_1001"));
}

#[test]
fn detail_view_drops_media_paths_escaping_archive_root() {
    use super::browse::to_detail_view;
    use xarchive_storage::{ArchivedLibraryCard, ArchivedLibraryDetail, ArchivedLibraryMediaItem};

    let root = std::env::temp_dir().join(format!("xarchive-lib-view-test-{}", std::process::id()));
    let tweet_dir = root.join("alice/100");
    std::fs::create_dir_all(&tweet_dir).unwrap();
    std::fs::write(tweet_dir.join("01.jpg"), b"img").unwrap();

    let detail = ArchivedLibraryDetail {
        card: ArchivedLibraryCard {
            tweet_id: "100".into(),
            username: Some("alice".into()),
            display_name: None,
            text: None,
            created_at: None,
            archived_at: "now".into(),
            archive_directory: "alice/100".into(),
            media_count: 2,
            media_kinds: vec!["photo".into()],
            preview_relative_path: Some("01.jpg".into()),
            tags: vec![],
            telegram_delivery_state: None,
            telegram_message_id: None,
            telegram_chat_id: None,
            local_media_purged_at: None,
        },
        media: vec![
            ArchivedLibraryMediaItem {
                media_index: 1,
                media_type: "photo".into(),
                relative_path: "01.jpg".into(),
                sha256: None,
                file_size: Some(3),
            },
            ArchivedLibraryMediaItem {
                media_index: 2,
                media_type: "photo".into(),
                relative_path: "../secret.jpg".into(),
                sha256: None,
                file_size: Some(3),
            },
        ],
    };
    let view = to_detail_view(&root, detail);
    assert!(view.preview_path.is_some());
    assert!(view.media[0].full_path.is_some());
    assert!(view.media[1].full_path.is_none());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn rebuild_library_index_imports_tweet_json_and_is_idempotent() {
    let root =
        std::env::temp_dir().join(format!("xarchive-lib-rebuild-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let tweet_dir = root.join("Tweets/2088578911433073025");
    std::fs::create_dir_all(&tweet_dir).unwrap();
    std::fs::write(tweet_dir.join("01.jpg"), b"img").unwrap();
    std::fs::write(
            tweet_dir.join("tweet.json"),
            r#"{
              "schema_version": 1,
              "tweet_id": "2088578911433073025",
              "url": "https://x.com/i/status/2088578911433073025",
              "tweet_type": "post",
              "author": { "user_id": "1863983932351676416", "username": "alice", "display_name": "Alice" },
              "created_at": "2026-08-15 10:49:51",
              "text": "hello rebuilt",
              "media": [{
                "index": 1,
                "media_id": "media-01",
                "media_type": "photo",
                "file": "01.jpg",
                "mime_type": "image/jpeg",
                "size_bytes": 3,
                "sha256": "0000000000000000000000000000000000000000000000000000000000000000"
              }],
              "archived_at": "1797166545848",
              "reply_to": null
            }"#,
        )
        .unwrap();

    let db_path = root.join("test.sqlite");
    let database = xarchive_storage::Database::open(&db_path).unwrap();

    let first = super::rebuild_library_index_at(&database, &root).unwrap();
    assert_eq!(first.scanned, 1);
    assert_eq!(first.imported, 1);
    assert_eq!(first.skipped, 0);
    assert_eq!(first.failed, 0);

    let page = database
        .query_archived_library(&xarchive_storage::ArchivedLibraryFilter::default())
        .unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].tweet_id, "2088578911433073025");
    assert_eq!(
        page.items[0].archive_directory,
        "Tweets/2088578911433073025"
    );

    let second = super::rebuild_library_index_at(&database, &root).unwrap();
    assert_eq!(second.scanned, 1);
    assert_eq!(second.imported, 0);
    assert_eq!(second.skipped, 1);
    assert_eq!(second.failed, 0);

    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn library_purge_blocks_traversal_keeps_thumbnails_and_is_idempotent() {
    let root = std::env::temp_dir().join(format!(
        "xarchive-lib-purge-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = std::fs::remove_dir_all(&root);
    let archive_root = root.join("archive");
    let tweet_dir = archive_root.join("alice/501");
    std::fs::create_dir_all(&tweet_dir).unwrap();
    let outside_secret = root.join("outside.jpg");
    std::fs::write(&outside_secret, b"keep-outside").unwrap();
    let orig_media = tweet_dir.join("01.jpg");
    std::fs::write(&orig_media, b"original-bytes").unwrap();
    let thumb_file = tweet_dir.join("01_thumb.jpg");
    std::fs::write(&thumb_file, b"thumb").unwrap();
    let tweet_json = tweet_dir.join("tweet.json");
    std::fs::write(&tweet_json, b"{}").unwrap();

    let db = xarchive_storage::Database::open_in_memory().unwrap();
    let user = db
        .upsert_user("1", Some("alice"), Some("Alice"), "now")
        .unwrap();
    let row = db
        .insert_tweet_for_user(
            "501",
            "https://x.com/alice/status/501",
            "post",
            "purge test",
            Some(user),
            "2026-10-01T00:00:00Z",
        )
        .unwrap();
    db.execute_batch(&format!(
            "UPDATE tweets SET archive_directory = 'alice/501', archived_at = '2026-10-01T00:00:00Z' WHERE id = {row};
             INSERT INTO media (tweet_id, media_index, media_type, relative_path, size_bytes, created_at, updated_at)
             VALUES ({row}, 1, 'photo', 'alice/501/01.jpg', 14, 'now', 'now'),
                    ({row}, 2, 'photo', '../outside.jpg', 12, 'now', 'now');
             INSERT INTO media_assets (tweet_id, media_index, media_type, local_rel_path, local_state, created_at, updated_at)
             VALUES ('501', 1, 'photo', 'alice/501/01.jpg', 'present', 'now', 'now');
             INSERT INTO tg_deliveries (tweet_id, media_asset_id, chat_id, message_id, upload_mode, delivery_state, source, sent_at)
             VALUES ('501', 1, '-1001', 77, 'photo', 'active', 'bot_push', '2026-10-02T00:00:00Z');"
        ))
        .unwrap();

    let preview =
        super::preview_library_purge_at(&db, &archive_root, 30, "2026-11-21T00:00:00Z").unwrap();
    assert_eq!(preview.eligible_tweets, 1);
    assert_eq!(preview.existing_files, 1);
    assert_eq!(preview.reclaimable_bytes, 14);
    assert_eq!(preview.skipped_unsafe_paths, 1);
    assert!(orig_media.exists(), "dry-run must not delete files");

    let exec = super::execute_library_purge_at(
        &db,
        &archive_root,
        30,
        "2026-11-21T00:00:00Z",
        "2026-12-21T00:00:00Z",
    )
    .unwrap();
    assert_eq!(exec.purged_tweets, 1);
    assert_eq!(exec.deleted_files, 1);
    assert_eq!(exec.freed_bytes, 14);
    assert_eq!(exec.skipped_unsafe_paths, 1);
    assert!(!orig_media.exists(), "original media deleted");
    assert!(
        outside_secret.exists(),
        "outside path must never be deleted"
    );
    assert!(thumb_file.exists(), "thumbnail must be preserved");
    assert!(tweet_json.exists(), "metadata file must be preserved");

    // Strictly matches runner.rs: local_media_purged_at updated, media_assets.local_state unchanged.
    let detail = db.get_archived_tweet_detail("501").unwrap().unwrap();
    assert_eq!(
        detail.card.local_media_purged_at.as_deref(),
        Some("2026-12-21T00:00:00Z")
    );
    let asset = db.list_media_assets_for_tweet("501").unwrap();
    assert_eq!(asset[0].local_state, "present");

    // Idempotent second run.
    let second = super::execute_library_purge_at(
        &db,
        &archive_root,
        30,
        "2026-11-21T00:00:00Z",
        "2026-12-21T00:01:00Z",
    )
    .unwrap();
    assert_eq!(second.purged_tweets, 0);
    assert_eq!(second.deleted_files, 0);
    assert_eq!(second.freed_bytes, 0);

    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn library_purge_accounts_for_shared_hard_links() {
    let root = std::env::temp_dir().join(format!(
        "xarchive-purge-dedup-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let archive_root = root.join("archive");
    let dir_a = archive_root.join("alice/601");
    let dir_b = archive_root.join("bob/602");
    std::fs::create_dir_all(&dir_a).unwrap();
    std::fs::create_dir_all(&dir_b).unwrap();
    let bytes = b"shared-hardlink-bytes";
    let len = bytes.len() as u64;
    let file_a = dir_a.join("01.jpg");
    let file_b = dir_b.join("01.jpg");
    std::fs::write(&file_a, bytes).unwrap();
    std::fs::hard_link(&file_a, &file_b).unwrap();

    let db = xarchive_storage::Database::open_in_memory().unwrap();
    let user_a = db
        .upsert_user("1", Some("alice"), Some("Alice"), "now")
        .unwrap();
    let user_b = db
        .upsert_user("2", Some("bob"), Some("Bob"), "now")
        .unwrap();
    let row_a = db
        .insert_tweet_for_user(
            "601",
            "https://x.com/alice/status/601",
            "post",
            "dedup a",
            Some(user_a),
            "2026-10-01T00:00:00Z",
        )
        .unwrap();
    let row_b = db
        .insert_tweet_for_user(
            "602",
            "https://x.com/bob/status/602",
            "post",
            "dedup b",
            Some(user_b),
            "2026-11-10T00:00:00Z",
        )
        .unwrap();
    db.execute_batch(&format!(
            "UPDATE tweets SET archive_directory = 'alice/601', archived_at = '2026-10-01T00:00:00Z' WHERE id = {row_a};
             UPDATE tweets SET archive_directory = 'bob/602', archived_at = '2026-11-10T00:00:00Z' WHERE id = {row_b};
             INSERT INTO media (tweet_id, media_index, media_type, relative_path, size_bytes, content_link_group, created_at, updated_at)
             VALUES ({row_a}, 1, 'photo', 'alice/601/01.jpg', {len}, 'hl:test', 'now', 'now'),
                    ({row_b}, 1, 'photo', 'bob/602/01.jpg', {len}, 'hl:test', 'now', 'now');
             INSERT INTO media_assets (tweet_id, media_index, media_type, local_rel_path, local_state, created_at, updated_at)
             VALUES ('601', 1, 'photo', 'alice/601/01.jpg', 'present', 'now', 'now'),
                    ('602', 1, 'photo', 'bob/602/01.jpg', 'present', 'now', 'now');
             INSERT INTO tg_deliveries (tweet_id, media_asset_id, chat_id, message_id, upload_mode, delivery_state, source, sent_at)
             VALUES ('601', 1, '-1001', 10, 'photo', 'active', 'bot_push', '2026-10-02T00:00:00Z'),
                    ('602', 2, '-1001', 11, 'photo', 'active', 'bot_push', '2026-11-15T00:00:00Z');"
        ))
        .unwrap();

    // Purge only A (cutoff before B's sent_at): directory entry removed, 0 physical bytes freed, B intact.
    let preview_a =
        super::preview_library_purge_at(&db, &archive_root, 30, "2026-10-15T00:00:00Z").unwrap();
    assert_eq!(preview_a.eligible_tweets, 1);
    assert_eq!(preview_a.existing_files, 1);
    assert_eq!(preview_a.reclaimable_bytes, 0);

    let exec_a = super::execute_library_purge_at(
        &db,
        &archive_root,
        30,
        "2026-10-15T00:00:00Z",
        "2026-12-01T00:00:00Z",
    )
    .unwrap();
    assert_eq!(exec_a.purged_tweets, 1);
    assert_eq!(exec_a.deleted_files, 1);
    assert_eq!(exec_a.freed_bytes, 0);
    assert!(!file_a.exists());
    assert!(file_b.exists());
    assert_eq!(std::fs::read(&file_b).unwrap(), bytes);

    // Purge B (last remaining unpurged reference): physical bytes counted once.
    let preview_b =
        super::preview_library_purge_at(&db, &archive_root, 30, "2026-12-01T00:00:00Z").unwrap();
    assert_eq!(preview_b.eligible_tweets, 1);
    assert_eq!(preview_b.existing_files, 1);
    assert_eq!(preview_b.reclaimable_bytes, len);

    let exec_b = super::execute_library_purge_at(
        &db,
        &archive_root,
        30,
        "2026-12-01T00:00:00Z",
        "2026-12-20T00:00:00Z",
    )
    .unwrap();
    assert_eq!(exec_b.purged_tweets, 1);
    assert_eq!(exec_b.deleted_files, 1);
    assert_eq!(exec_b.freed_bytes, len);
    assert!(!file_b.exists());

    // Second run is idempotent.
    let again = super::execute_library_purge_at(
        &db,
        &archive_root,
        30,
        "2026-12-01T00:00:00Z",
        "2026-12-21T00:00:00Z",
    )
    .unwrap();
    assert_eq!(again.purged_tweets, 0);
    assert_eq!(again.deleted_files, 0);
    assert_eq!(again.freed_bytes, 0);

    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn delete_archived_tweets_supports_db_only_and_optional_local_folder_removal() {
    let root = std::env::temp_dir().join(format!(
        "xarchive-delete-archived-tweets-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    let archive_root = root.join("archive");
    let dir_a = archive_root.join("Tweets").join("701");
    let dir_b = archive_root.join("Tweets").join("702");
    std::fs::create_dir_all(&dir_a).unwrap();
    std::fs::create_dir_all(&dir_b).unwrap();
    std::fs::write(dir_a.join("01.jpg"), b"img-a").unwrap();
    std::fs::write(dir_b.join("01.jpg"), b"img-b").unwrap();

    let db = xarchive_storage::Database::open_in_memory().unwrap();
    let row_a = db
        .insert_tweet(
            "701",
            "https://x.com/i/status/701",
            "post",
            "keep local files",
            "2026-12-20T00:00:00Z",
        )
        .unwrap();
    let row_b = db
        .insert_tweet(
            "702",
            "https://x.com/i/status/702",
            "post",
            "delete local files too",
            "2026-12-20T00:00:00Z",
        )
        .unwrap();
    let row_c = db
        .insert_tweet(
            "703",
            "https://x.com/i/status/703",
            "post",
            "unsafe relative path",
            "2026-12-20T00:00:00Z",
        )
        .unwrap();
    db.execute_batch(&format!(
        "UPDATE tweets SET archive_directory = 'Tweets/701', archived_at = '2026-12-20T00:00:00Z' WHERE id = {row_a};
         UPDATE tweets SET archive_directory = 'Tweets/702', archived_at = '2026-12-20T00:00:00Z' WHERE id = {row_b};
         UPDATE tweets SET archive_directory = '../escape', archived_at = '2026-12-20T00:00:00Z' WHERE id = {row_c};
         INSERT INTO media_assets (tweet_id, media_index, media_type, local_rel_path, local_state, created_at, updated_at)
         VALUES ('701', 1, 'photo', 'Tweets/701/01.jpg', 'present', 'now', 'now'),
                ('702', 1, 'photo', 'Tweets/702/01.jpg', 'present', 'now', 'now');
         INSERT INTO tg_deliveries (tweet_id, media_asset_id, chat_id, message_id, upload_mode, delivery_state, source, sent_at)
         VALUES ('701', 1, '-1001', 7010, 'photo', 'active', 'bot_push', 'now'),
                ('702', 2, '-1001', 7020, 'photo', 'active', 'bot_push', 'now');"
    ))
    .unwrap();

    // 1. Delete DB record only (preserve local folder).
    let res_db_only =
        super::delete_archived_tweets_at(&db, &archive_root, &["701".to_owned()], false).unwrap();
    assert_eq!(res_db_only.deleted_tweets, 1);
    assert_eq!(res_db_only.deleted_directories, 0);
    assert!(dir_a.exists());
    assert!(!db.is_tweet_archived("701").unwrap());

    // 2. Delete DB record + local folder, and safely skip path escape.
    let res_with_files = super::delete_archived_tweets_at(
        &db,
        &archive_root,
        &["702".to_owned(), "703".to_owned()],
        true,
    )
    .unwrap();
    assert_eq!(res_with_files.deleted_tweets, 2);
    assert_eq!(res_with_files.deleted_directories, 1);
    assert_eq!(res_with_files.skipped_unsafe_paths, 1);
    assert!(!dir_b.exists());
    assert!(!db.is_tweet_archived("702").unwrap());
    assert!(!db.is_tweet_archived("703").unwrap());

    let _ = std::fs::remove_dir_all(root);
}
