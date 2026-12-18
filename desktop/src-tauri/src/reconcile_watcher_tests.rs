use super::*;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xarchive-watcher-{name}-{}-{}",
        std::process::id(),
        crate::runtime::timestamp_marker()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn minimal_export_json(channel_id: i64) -> String {
    serde_json::json!({
        "name": "Test Archive",
        "type": "private_channel",
        "id": channel_id,
        "messages": []
    })
    .to_string()
}

#[test]
fn discovers_result_json_in_nested_chat_export_subdirectory() {
    let root = temp_dir("nested");
    let sub = root.join("ChatExport_2026-12-18");
    fs::create_dir_all(&sub).unwrap();
    let file = sub.join("result.json");
    fs::write(&file, minimal_export_json(123456)).unwrap();

    let found = discover_result_json_files(&root).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0], file);

    let _ = fs::remove_dir_all(root);
}

#[test]
fn debounce_and_json_guard_block_incomplete_or_corrupted_file() {
    let root = temp_dir("corrupt");
    let file = root.join("result.json");
    fs::write(&file, "{ \"name\": \"broken").unwrap();

    let mut pending = HashMap::new();
    assert_eq!(
        check_file_stability(&file, &mut pending, true),
        StabilityOutcome::PendingDebounce
    );
    assert!(matches!(
        check_file_stability(&file, &mut pending, true),
        StabilityOutcome::NotReady(_)
    ));

    fs::write(&file, minimal_export_json(999)).unwrap();
    assert_eq!(
        check_file_stability(&file, &mut pending, true),
        StabilityOutcome::PendingDebounce
    );
    assert!(matches!(
        check_file_stability(&file, &mut pending, true),
        StabilityOutcome::Stable(_)
    ));

    let _ = fs::remove_dir_all(root);
}

#[test]
fn deduplicates_unchanged_file_and_isolates_chat_id_mismatch() {
    let root = temp_dir("dedup");
    let sub = root.join("ChatExport_2026-12-18");
    fs::create_dir_all(&sub).unwrap();
    let file = sub.join("result.json");
    fs::write(&file, minimal_export_json(111222)).unwrap();

    let db = Database::open_in_memory().unwrap();
    let config = ReconcileWatchConfig {
        watch_enabled: true,
        watch_dir: Some(root.display().to_string()),
        watch_mode: WATCH_MODE_PREVIEW_NOTIFY.to_owned(),
        watch_include_local_disk_check: false,
    };
    let mut tracker = WatcherTracker::default();

    let first = poll_watch_dir_once(
        &db,
        &root,
        "-100999888",
        &config,
        &mut tracker,
        true,
        "2026-12-18T10:00:00Z",
    )
    .unwrap();
    assert!(first.is_none());

    let second = poll_watch_dir_once(
        &db,
        &root,
        "-100999888",
        &config,
        &mut tracker,
        true,
        "2026-12-18T10:00:02Z",
    )
    .unwrap()
    .expect("event expected");
    assert!(second.preview_report.is_none());
    assert!(second.error.as_deref().unwrap_or("").contains("mismatch"));

    let third = poll_watch_dir_once(
        &db,
        &root,
        "-100999888",
        &config,
        &mut tracker,
        true,
        "2026-12-18T10:00:04Z",
    )
    .unwrap();
    assert!(third.is_none());

    let _ = fs::remove_dir_all(root);
}
