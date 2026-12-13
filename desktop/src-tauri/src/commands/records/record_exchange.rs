use std::sync::Mutex;
#[cfg(any(target_os = "linux", windows))]
use std::time::Duration;

use tauri::State;
use xarchive_core::DownloadRecord;
use xarchive_storage::Database;
use xarchive_storage::record_evidence::RecordEvidenceVerdict;
use xarchive_storage::record_import::{AcceptedRecord, RecordImportOutcome};
#[cfg(target_os = "linux")]
use xarchive_workflow::maintenance::WorkspaceGuard;

use crate::RuntimeState;
use crate::executor::CancellationToken;

use super::export::{serialize_batch_record_export, serialize_record_export_with_account};
use super::import_document::{
    RecordImportDocument, RecordImportOutcomeResponse, RecordImportPreviewEntry,
    RecordImportPreviewResponse, record_import_revision, record_import_root,
};
use super::import_evidence::{record_import_media_probe, verify_accepted_media_evidence};

impl From<RecordImportOutcome> for RecordImportOutcomeResponse {
    fn from(outcome: RecordImportOutcome) -> Self {
        match outcome {
            RecordImportOutcome::Committed {
                accepted,
                identical,
            } => RecordImportOutcomeResponse {
                status: "Committed".to_owned(),
                accepted,
                identical,
                identities: Vec::new(),
                failures: Vec::new(),
            },
            RecordImportOutcome::Conflicts { identities } => RecordImportOutcomeResponse {
                status: "Conflicts".to_owned(),
                accepted: 0,
                identical: 0,
                identities,
                failures: Vec::new(),
            },
            RecordImportOutcome::RolledBack { failures } => RecordImportOutcomeResponse {
                status: "RolledBack".to_owned(),
                accepted: 0,
                identical: 0,
                identities: Vec::new(),
                failures,
            },
        }
    }
}

pub(super) struct RecordImportWait;
impl Drop for RecordImportWait {
    fn drop(&mut self) {
        if let Ok(mut token) = RECORD_IMPORT_CANCELLATION.lock() {
            *token = None;
        }
    }
}

pub(super) static RECORD_IMPORT_CANCELLATION: Mutex<Option<CancellationToken>> = Mutex::new(None);

pub(super) fn serialize_persisted_record(
    database: &Database,
    tweet_id: &str,
    format: &str,
    kind: Option<&str>,
    archive_root: Option<&str>,
) -> Result<String, String> {
    let raw = database
        .merged_metadata_json(tweet_id)
        .map_err(|e| e.to_string())?
        .ok_or("job has no canonical archived metadata")?;
    let exchange_kind = match kind.unwrap_or("download") {
        "download" => xarchive_core::DOWNLOAD_RECORDS_KIND,
        "archive" => xarchive_core::ARCHIVE_RECORDS_KIND,
        _ => return Err("record kind must be download or archive".into()),
    };
    let handle = database
        .exchange_account_handle(exchange_kind, tweet_id)
        .map_err(|e| e.to_string())?;
    let download_json = serialize_record_export_with_account(&raw, "json", handle)?;
    let mut download_document = xarchive_core::DownloadRecordsDocument::from_json(&download_json)
        .map_err(|e| e.to_string())?;
    match kind.unwrap_or("download") {
        "download" => match format {
            "json" => download_document.to_json(),
            "yaml" => download_document.to_yaml(),
            _ => return Err("record format must be json or yaml".into()),
        }
        .map_err(|e| e.to_string()),
        "archive" => {
            let root = record_import_root(archive_root.unwrap_or(""))?;
            let facts = database
                .tweet_archive_facts(tweet_id)
                .map_err(|e| e.to_string())?
                .ok_or("tweet has no published archive facts")?;
            let directory =
                std::fs::canonicalize(&facts.archive_directory).map_err(|e| e.to_string())?;
            let relative = directory
                .strip_prefix(&root)
                .map_err(|_| "archive is outside export root")?;
            let final_path = if relative.as_os_str().is_empty() {
                ".".to_owned()
            } else {
                relative
                    .to_str()
                    .ok_or("archive path must be UTF-8")?
                    .to_owned()
            };
            let download = download_document.records.remove(0);
            #[cfg(windows)]
            let final_path = final_path.replace('\\', "/");
            let record = xarchive_core::ArchiveRecord {
                account_handle: download.account_handle,
                metadata: download.metadata,
                final_path,
            };
            if facts.media.len() != record.metadata.media.len()
                || record.metadata.media.iter().any(|media| {
                    !facts.media.iter().any(|fact| {
                        fact.media_index == media.index
                            && fact.media_id == media.media_id
                            && fact.media_type == media.media_type
                            && fact.mime_type == media.mime_type
                            && fact.relative_path == media.file
                            && fact.size_bytes == Some(media.size_bytes)
                            && fact.sha256.as_ref() == Some(&media.sha256)
                    })
                })
            {
                return Err("published media facts differ from canonical metadata".into());
            }
            if let RecordEvidenceVerdict::Preserve { reason } =
                xarchive_storage::record_evidence::preview_archive_record(
                    &record,
                    &root,
                    record_import_media_probe,
                )
            {
                return Err(reason);
            }
            let document = xarchive_core::ArchiveRecordsDocument::new(vec![record]);
            match format {
                "json" => document.to_json(),
                "yaml" => document.to_yaml(),
                _ => return Err("record format must be json or yaml".into()),
            }
            .map_err(|e| e.to_string())
        }
        _ => Err("record kind must be download or archive".into()),
    }
}

#[cfg(windows)]
pub(super) fn record_import_wait(
    lock_dir: &std::path::Path,
    cancellation: &CancellationToken,
    timeout: std::time::Duration,
) -> Result<xarchive_workflow::maintenance::MaintenanceGuard, String> {
    let deadline = std::time::Instant::now() + timeout;
    match xarchive_workflow::maintenance::WorkspaceGuard::drain(lock_dir, || {
        cancellation.is_cancelled() || std::time::Instant::now() >= deadline
    }) {
        Ok(guard) => Ok(guard),
        Err(xarchive_workflow::coordination::LockError::Io) => {
            Err("workspace maintenance unavailable: cannot open the coordination lock".into())
        }
        Err(_) if cancellation.is_cancelled() => {
            Err("record import cancelled while waiting for workspace maintenance".into())
        }
        Err(_) if std::time::Instant::now() >= deadline => {
            Err("record import timed out waiting for workspace maintenance".into())
        }
        Err(error) => Err(format!("workspace maintenance unavailable: {error}")),
    }
}

/// Export persisted canonical metadata for a chosen job, never runtime config.
#[tauri::command]
pub(crate) fn export_record_exchange(
    state: State<'_, Mutex<RuntimeState>>,
    job_id: String,
    format: String,
    kind: Option<String>,
    archive_root: Option<String>,
    tweet_id: Option<String>,
    batch_id: Option<String>,
) -> Result<String, String> {
    let state = state.lock().map_err(|_| "runtime state lock poisoned")?;
    let database = state.database.as_ref().ok_or("database unavailable")?;
    if !job_id.trim().is_empty() && tweet_id.as_ref().is_some_and(|id| !id.trim().is_empty()) {
        return Err("choose exactly one export scope: job, tweet or batch".into());
    }
    if let Some(batch_id) = batch_id.filter(|id| !id.trim().is_empty()) {
        if !job_id.trim().is_empty() || tweet_id.as_ref().is_some_and(|id| !id.trim().is_empty()) {
            return Err("choose exactly one export scope: job, tweet or batch".into());
        }
        return serialize_batch_record_export(
            database,
            &batch_id,
            &format,
            kind.as_deref(),
            archive_root.as_deref(),
        );
    }
    let tweet_id = match tweet_id.filter(|id| !id.trim().is_empty()) {
        Some(id) => id,
        None => {
            database
                .job_summary(&job_id)
                .map_err(|e| e.to_string())?
                .ok_or("job not found")?
                .tweet_id
        }
    };
    serialize_persisted_record(
        database,
        &tweet_id,
        &format,
        kind.as_deref(),
        archive_root.as_deref(),
    )
}

/// Pure F3 preview: re-checks every accepted record's media evidence against
/// the archive root without writing any durable state.
#[tauri::command]
pub(crate) fn preview_record_import(
    state: State<'_, Mutex<RuntimeState>>,
    records_json: String,
    archive_root: String,
) -> Result<RecordImportPreviewResponse, String> {
    let document = RecordImportDocument::parse(&records_json)?;
    let root = record_import_root(&archive_root)?;
    let records = document.records();
    let state = state.lock().map_err(|_| "runtime state lock poisoned")?;
    let database = state.database.as_ref().ok_or("database unavailable")?;
    let verdicts = document.evidence(&root);
    let entries = records.iter().map(DownloadRecord::identity).zip(verdicts);
    Ok(RecordImportPreviewResponse {
        revision: record_import_revision(&records_json, &root)?,
        entries: entries
            .into_iter()
            .enumerate()
            .map(|(index, (identity, verdict))| {
                let conflict = if matches!(verdict, RecordEvidenceVerdict::Accept) {
                    match &document {
                        RecordImportDocument::Download(document) => database
                            .download_record_conflict(
                                &document.records[index],
                                root.to_str().ok_or("root must be UTF-8")?,
                            ),
                        RecordImportDocument::Archive(document) => {
                            database.archive_record_conflict(&document.records[index], &root)
                        }
                    }
                    .map_err(|e| e.to_string())?
                } else {
                    None
                };
                let verdict = match conflict {
                    Some(reason) => RecordEvidenceVerdict::Preserve { reason },
                    None => verdict,
                };
                let (verdict_str, reason) = match verdict {
                    RecordEvidenceVerdict::Accept => ("accept".to_owned(), None),
                    RecordEvidenceVerdict::Preserve { reason } => {
                        ("preserve".to_owned(), Some(reason))
                    }
                };
                Ok(RecordImportPreviewEntry {
                    identity: format!("{}/{}", identity.account_handle, identity.tweet_id),
                    verdict: verdict_str,
                    reason,
                })
            })
            .collect::<Result<Vec<_>, String>>()?,
    })
}

#[tauri::command]
pub(crate) fn cancel_record_import() -> Result<(), String> {
    if let Some(token) = RECORD_IMPORT_CANCELLATION
        .lock()
        .map_err(|_| "import cancellation lock poisoned")?
        .as_ref()
    {
        token.cancel();
    }
    Ok(())
}

#[tauri::command]
pub(crate) async fn accept_record_import(
    state: State<'_, Mutex<RuntimeState>>,
    records_json: String,
    accepted_json: String,
    tweet_id: String,
    archive_directory: String,
    expected_revision: String,
) -> Result<RecordImportOutcomeResponse, String> {
    #[cfg(not(any(target_os = "linux", windows)))]
    {
        let _ = (
            state,
            records_json,
            accepted_json,
            tweet_id,
            archive_directory,
            expected_revision,
        );
        return Err("record import accept is not implemented on this platform".into());
    }
    #[cfg(any(target_os = "linux", windows))]
    {
        let cancellation = CancellationToken::new();
        {
            let mut active = RECORD_IMPORT_CANCELLATION
                .lock()
                .map_err(|_| "import cancellation lock poisoned")?;
            if active.is_some() {
                return Err("another record import is active".into());
            }
            *active = Some(cancellation.clone());
        }
        let _wait = RecordImportWait;
        let now = crate::clock::now_iso();
        // Kept for command compatibility; tweet identities come from each record.
        let _ = tweet_id;
        let document = RecordImportDocument::parse(&records_json)?;
        let records = document.records();
        let accepted: Vec<AcceptedRecord> = serde_json::from_str(&accepted_json)
            .map_err(|error| format!("invalid accepted: {error}"))?;

        let database_path = {
            let state = state.lock().map_err(|_| "runtime state lock poisoned")?;
            state.executor.database_path().to_owned()
        };
        let lock_dir = database_path
            .parent()
            .ok_or("database path has no parent")?
            .join("locks");
        let wait_token = cancellation.clone();
        let _maintenance = tauri::async_runtime::spawn_blocking(move || {
            #[cfg(windows)]
            {
                record_import_wait(&lock_dir, &wait_token, Duration::from_secs(30))
            }
            #[cfg(target_os = "linux")]
            {
                let deadline = std::time::Instant::now() + Duration::from_secs(30);
                WorkspaceGuard::drain(&lock_dir, || {
                    wait_token.is_cancelled() || std::time::Instant::now() >= deadline
                })
                .map_err(|error| format!("workspace maintenance unavailable: {error}"))
            }
        })
        .await
        .map_err(|error| format!("record import maintenance task failed: {error}"))??;

        let state = state.lock().map_err(|_| "runtime state lock poisoned")?;
        if state.executor.database_path() != database_path {
            return Err("record import workspace changed; preview again".into());
        }
        let database = state.database.as_ref().ok_or("database unavailable")?;

        let root = record_import_root(&archive_directory)?;
        #[cfg(windows)]
        let _root_pin = xarchive_workflow::windows_filesystem::PinnedPath::directory(&root, false)
            .map_err(|error| format!("archive root pin: {error}"))?;
        if record_import_revision(&records_json, &root)? != expected_revision {
            return Err("record import preview is stale; preview again".into());
        }
        #[cfg(windows)]
        let _evidence_pins = {
            let mut pins = crate::windows_record_import::EvidencePins::new(&root)?;
            for selected in &accepted {
                let record = records
                    .get(selected.index)
                    .ok_or("accepted selection index out of range")?;
                let directory = match &document {
                    RecordImportDocument::Archive(document) => {
                        let directory = &document.records[selected.index].final_path;
                        pins.add(directory, true)?;
                        std::path::PathBuf::from(directory)
                    }
                    RecordImportDocument::Download(_) => std::path::PathBuf::new(),
                };
                for media in &record.metadata.media {
                    let path = directory.join(&media.file);
                    pins.add(path.to_str().ok_or("media path must be UTF-8")?, false)?;
                }
            }
            pins
        };
        let verdicts = document.evidence(&root);
        for item in &accepted {
            if let Some(RecordEvidenceVerdict::Preserve { reason }) = verdicts.get(item.index) {
                return Err(format!("accepted-set index {}: {reason}", item.index));
            }
        }
        let archive_directory = root.to_str().ok_or("archive root must be UTF-8")?;
        // Validate the entire selection independently of record kind. Archive
        // evidence was resolved using P1 above; do not probe it relative to root.
        if accepted.is_empty() {
            return Err("accepted selection must not be empty".into());
        }
        let mut seen = std::collections::HashSet::new();
        for item in &accepted {
            if item.index >= records.len() || !seen.insert(item.index) {
                return Err("accepted selection has duplicate or out-of-range indices".into());
            }
        }
        let verified_accepted = match &document {
            RecordImportDocument::Download(_) => {
                verify_accepted_media_evidence(&records, &accepted, archive_directory)
                    .map_err(|error| format!("media evidence verification failed: {error}"))?
            }
            RecordImportDocument::Archive(_) => accepted,
        };

        if cancellation.is_cancelled() {
            return Err("record import cancelled before commit".into());
        }

        let outcome = match &document {
            RecordImportDocument::Download(_) => database.import_accepted_records(
                &records,
                &verified_accepted,
                &now,
                archive_directory,
            ),
            RecordImportDocument::Archive(document) => database.import_accepted_archive_records(
                &document.records,
                &verified_accepted,
                &now,
                &root,
            ),
        }
        .map_err(|error| format!("import failed: {error}"))?;

        Ok(RecordImportOutcomeResponse::from(outcome))
    }
}
