//! `archive_service` — local coverage.

use super::*;

#[test]
fn persists_transition_and_event() {
    let mut database = Database::open_in_memory().expect("database");
    let tweet_id = database
        .insert_tweet("1", "https://x.com/a/status/1", "post", "", "now")
        .expect("tweet");
    database
        .create_archive_job("job-1", tweet_id, "now")
        .expect("job");
    database
        .transition_job("job-1", JobState::Validating, "later")
        .expect("transition");
    assert_eq!(
        database.job_state("job-1").expect("state"),
        JobState::Validating
    );
    assert_eq!(database.count_job_events("job-1").expect("events"), 1);
}

#[test]
fn protects_files_and_commits_staging() {
    let root = temp_root();
    let store = FileStore::new(&root).expect("store");
    let staging = store.staging_dir("job-1").expect("staging");
    fs::write(staging.join("01.txt"), b"hello").expect("file");
    assert_eq!(
        FileStore::sha256(staging.join("01.txt")).expect("hash"),
        "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
    );
    assert!(matches!(
        store.write_text("../escape.txt", "nope"),
        Err(StorageError::InvalidPath)
    ));
    let destination = store
        .commit_staging("job-1", Path::new("Users/alice/2026/09/1"))
        .expect("commit");
    assert!(destination.join("01.txt").is_file());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn staging_job_id_with_iso_timestamp_is_resolvable() {
    let root = temp_root();
    let store = FileStore::new(&root).expect("store");
    let job_id = "archive-2104110366951383099-2026-09-13T00:00:00Z";
    let staging = store.staging_dir(job_id).expect("staging");

    #[cfg(windows)]
    assert!(
        !staging
            .file_name()
            .expect("staging component")
            .to_string_lossy()
            .contains(':')
    );

    fs::write(staging.join("01.txt"), b"hello").expect("file");
    assert!(
        store
            .recovery_directory_exists(job_id, "_staging")
            .expect("staging recovery lookup")
    );
    let destination = store
        .commit_staging(job_id, Path::new("Users/alice/2026/09/13"))
        .expect("commit");
    assert_eq!(
        fs::read(destination.join("01.txt")).expect("read"),
        b"hello"
    );
    assert!(
        !store
            .recovery_directory_exists(job_id, "_staging")
            .expect("staging recovery lookup after commit")
    );
    let _ = fs::remove_dir_all(root);
}
