use super::*;

fn setup_archive_tweet(
    db: &Database,
    archive_root: &Path,
    tweet_id: &str,
    rel_dir: &str,
    bytes: &[u8],
    sha256: Option<&str>,
    purged_at: Option<&str>,
) -> (i64, i64, PathBuf) {
    let file_name = "01.jpg";
    let dir = archive_root.join(rel_dir);
    fs::create_dir_all(&dir).expect("create tweet dir");
    let file_path = dir.join(file_name);
    fs::write(&file_path, bytes).expect("write media file");
    let rel_path = format!("{rel_dir}/{file_name}");

    let row_id = db
        .insert_tweet(
            tweet_id,
            &format!("https://x.com/user/status/{tweet_id}"),
            "post",
            "dedup test",
            "2026-10-01T00:00:00Z",
        )
        .expect("insert tweet");
    db.connection
        .execute(
            "UPDATE tweets
             SET archive_directory = ?1,
                 archived_at = '2026-10-01T00:00:00Z',
                 local_media_purged_at = ?2
             WHERE id = ?3",
            params![rel_dir, purged_at, row_id],
        )
        .expect("mark tweet archived");
    let size_i64 = i64::try_from(bytes.len()).expect("size fits i64");
    db.connection
        .execute(
            "INSERT INTO media (tweet_id, media_index, media_type, relative_path, size_bytes, sha256, created_at, updated_at)
             VALUES (?1, 1, 'photo', ?2, ?3, ?4, '2026-10-01T00:00:00Z', '2026-10-01T00:00:00Z')",
            params![row_id, rel_path, size_i64, sha256],
        )
        .expect("insert media");
    let media_id = db.connection.last_insert_rowid();
    (row_id, media_id, file_path)
}

#[test]
fn hard_link_dedup_links_identical_files_and_updates_stats_atomically() {
    let root = temp_root();
    let files = FileStore::new(&root).expect("file store");
    let db = Database::open_in_memory().expect("db");
    let bytes = b"shared-media-payload-for-dedup-test";
    let tmp_file = root.join("probe.bin");
    fs::write(&tmp_file, bytes).expect("probe");
    let digest = FileStore::sha256(&tmp_file).expect("sha256");
    let _ = fs::remove_file(&tmp_file);
    let len = bytes.len() as u64;

    // A purged tweet with the same hash must never be selected as a link source.
    let (_purged_row, _purged_media, _purged_path) = setup_archive_tweet(
        &db,
        &root,
        "100",
        "alice/100",
        bytes,
        Some(&digest),
        Some("2026-10-02T00:00:00Z"),
    );
    let (_row1, media1, _path1) =
        setup_archive_tweet(&db, &root, "101", "alice/101", bytes, Some(&digest), None);
    let (row2, media2, path2) =
        setup_archive_tweet(&db, &root, "102", "bob/102", bytes, Some(&digest), None);

    let mut service = ArchiveService::new(db, files);
    let report = service
        .deduplicate_tweet_media_post_commit(row2, "2026-10-03T00:00:00Z")
        .expect("dedup pass");
    assert_eq!(report.hard_linked, 1);
    assert_eq!(report.fallback_copies, 0);
    assert_eq!(report.saved_bytes, len);
    assert_eq!(fs::read(&path2).expect("read linked target"), bytes);

    let expected_group = format!("hl:{digest}");
    let (g1, dup1): (Option<String>, Option<i64>) = service
        .database
        .connection
        .query_row(
            "SELECT content_link_group, duplicate_of_media_id FROM media WHERE id = ?1",
            [media1],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("query media1");
    let (g2, dup2): (Option<String>, Option<i64>) = service
        .database
        .connection
        .query_row(
            "SELECT content_link_group, duplicate_of_media_id FROM media WHERE id = ?1",
            [media2],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("query media2");
    assert_eq!(g1.as_deref(), Some(expected_group.as_str()));
    assert_eq!(dup1, None);
    assert_eq!(g2.as_deref(), Some(expected_group.as_str()));
    assert_eq!(dup2, Some(media1));

    let stats = service.database.library_storage_stats().expect("stats");
    assert_eq!(stats.total_bytes, len * 2);
    assert_eq!(stats.deduplicated_bytes, len);
    assert_eq!(stats.dedup_saved_bytes, len);
    assert_eq!(stats.deduplicated_media_files, 1);

    let _ = fs::remove_dir_all(root);
}

#[test]
fn hard_link_dedup_rejects_tampered_source_and_path_traversal() {
    let root = temp_root();
    let files = FileStore::new(&root).expect("file store");
    let db = Database::open_in_memory().expect("db");
    let bytes = b"authentic-bytes";
    let dir_a = root.join("alice/201");
    let dir_b = root.join("bob/202");
    fs::create_dir_all(&dir_a).expect("dir_a");
    fs::create_dir_all(&dir_b).expect("dir_b");
    let src = dir_a.join("01.jpg");
    let dst = dir_b.join("01.jpg");
    fs::write(&src, bytes).expect("src");
    fs::write(&dst, bytes).expect("dst");
    let digest = FileStore::sha256(&src).expect("sha256");

    // Path traversal and absolute path rejection.
    assert!(matches!(
        files.deduplicate_file_with_hard_link(
            Path::new("../outside.jpg"),
            Path::new("bob/202/01.jpg"),
            bytes.len() as u64,
            &digest
        ),
        Err(StorageError::InvalidPath)
    ));
    assert!(matches!(
        files.deduplicate_file_with_hard_link(&src, &dst, bytes.len() as u64, &digest),
        Err(StorageError::InvalidPath)
    ));
    // Self-link rejection.
    assert!(matches!(
        files.deduplicate_file_with_hard_link(
            Path::new("alice/201/01.jpg"),
            Path::new("alice/201/01.jpg"),
            bytes.len() as u64,
            &digest
        ),
        Err(StorageError::InvalidPath)
    ));
    // Tampered SHA-256 rejection.
    assert!(matches!(
        files.deduplicate_file_with_hard_link(
            Path::new("alice/201/01.jpg"),
            Path::new("bob/202/01.jpg"),
            bytes.len() as u64,
            &"0".repeat(64)
        ),
        Err(StorageError::InvalidMetadata(_))
    ));
    // Tampered byte length rejection.
    assert!(matches!(
        files.deduplicate_file_with_hard_link(
            Path::new("alice/201/01.jpg"),
            Path::new("bob/202/01.jpg"),
            bytes.len() as u64 + 1,
            &digest
        ),
        Err(StorageError::InvalidMetadata(_))
    ));

    // A symlink inside archive_root must also be rejected when the OS allows creating one.
    let outside = root.join("outside.jpg");
    fs::write(&outside, bytes).expect("outside");
    let link_path = dir_a.join("link.jpg");
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(&outside, &link_path).is_ok();
    #[cfg(windows)]
    let linked = std::os::windows::fs::symlink_file(&outside, &link_path).is_ok();
    #[cfg(not(any(unix, windows)))]
    let linked = false;
    if linked {
        assert!(matches!(
            files.deduplicate_file_with_hard_link(
                Path::new("alice/201/link.jpg"),
                Path::new("bob/202/01.jpg"),
                bytes.len() as u64,
                &digest
            ),
            Err(StorageError::InvalidPath)
        ));
    }

    drop(db);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn backfill_media_dedup_batch_hashes_missing_and_deduplicates_existing() {
    let root = temp_root();
    let files = FileStore::new(&root).expect("file store");
    let db = Database::open_in_memory().expect("db");
    let bytes = b"historical-duplicate-media-bytes";
    let len = bytes.len() as u64;

    let (_r1, media1, _p1) = setup_archive_tweet(&db, &root, "301", "alice/301", bytes, None, None);
    let (_r2, media2, _p2) = setup_archive_tweet(&db, &root, "302", "bob/302", bytes, None, None);

    let mut service = ArchiveService::new(db, files);
    let hash_only = service
        .backfill_media_dedup_batch(10, false)
        .expect("hash backfill");
    assert_eq!(hash_only.hashed_files, 2);
    assert_eq!(hash_only.hard_linked, 0);

    let g1: Option<String> = service
        .database
        .connection
        .query_row(
            "SELECT content_link_group FROM media WHERE id = ?1",
            [media1],
            |row| row.get(0),
        )
        .expect("g1");
    assert_eq!(g1, None);

    let dedup = service
        .backfill_media_dedup_batch(10, true)
        .expect("dedup backfill");
    assert_eq!(dedup.hashed_files, 0);
    assert_eq!(dedup.hard_linked, 1);
    assert_eq!(dedup.saved_bytes, len);

    let dup2: Option<i64> = service
        .database
        .connection
        .query_row(
            "SELECT duplicate_of_media_id FROM media WHERE id = ?1",
            [media2],
            |row| row.get(0),
        )
        .expect("dup2");
    assert_eq!(dup2, Some(media1));

    let _ = fs::remove_dir_all(root);
}
