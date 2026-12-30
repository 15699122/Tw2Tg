//! Watch execution runner: reuses the existing account-batch discovery and
//! dispatch pipeline, proxy settings, and cookie resolution without leaking
//! credentials into logs or events.

use std::sync::Mutex;
use std::time::Duration;

use tauri::{AppHandle, Manager};
use xarchive_sidecar_supervisor::SidecarSupervisor;
use xarchive_storage::{
    CreateAccountBatch, DEFAULT_TRANSIENT_FAILURE_COOLDOWN_MINUTES, Database, FileStore,
    MAX_RECENT_ARCHIVED_TWEET_IDS, WATCH_BACKFILL_ACTIVE, WATCH_SOURCE_BOOKMARKS,
    WatchTargetRecord, pick_newer_tweet_id,
};

use crate::RuntimeState;
use crate::batch::{BatchFilters, discovery_request, dispatch_batch_pass, run_account_discovery};
use crate::commands::settings::{
    read_downloader_settings, read_output_settings, snapshot_downloader_settings,
    validate_output_settings,
};
use crate::config::WatchConfig;
use crate::executor::CancellationToken;

use super::policy::compute_since_cutoff;

pub const DEFAULT_BOOKMARKS_CONSECUTIVE_KNOWN_STOP: u32 = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct WatchEarlyStopPlan {
    pub(crate) stop_after_tweet_id: Option<String>,
    pub(crate) stop_before_created_at: Option<String>,
    pub(crate) known_tweet_ids: Vec<String>,
    pub(crate) consecutive_known_stop: Option<u32>,
    pub(crate) max_candidates: Option<u32>,
    pub(crate) max_new_candidates: Option<u32>,
}

/// Build the source-aware `BatchFilters` and Sidecar early-stop parameters for
/// one watch target.
///
/// * `account` targets use lookback `since` + `stop_after_tweet_id` watermark.
/// * `bookmarks` targets NEVER truncate by posting time (`since` / Snowflake);
///   in incremental mode they use consecutive known-ID hits + `max_candidates` cap,
///   while in `backfill_mode == "active"` they disable `consecutive_known_stop`
///   and bound progress by `max_new_candidates` + a safe total scan ceiling.
pub(crate) fn build_watch_discovery_plan(
    database: &Database,
    target: &WatchTargetRecord,
    config: &WatchConfig,
) -> (BatchFilters, WatchEarlyStopPlan) {
    let max_candidates = Some(config.max_tweets_per_run.saturating_mul(2).clamp(1, 10_000));
    if target.source_type == WATCH_SOURCE_BOOKMARKS {
        let is_backfill = target.backfill_mode == WATCH_BACKFILL_ACTIVE;
        let cooldown_since = if is_backfill {
            None
        } else {
            compute_since_cutoff(
                Some(&crate::clock::now_iso()),
                DEFAULT_TRANSIENT_FAILURE_COOLDOWN_MINUTES as u32,
            )
        };
        let known_tweet_ids = database
            .list_recent_known_watch_tweet_ids_for_watch(
                MAX_RECENT_ARCHIVED_TWEET_IDS,
                cooldown_since.as_deref(),
            )
            .unwrap_or_default();
        let filters = BatchFilters {
            include_reposts: target.include_reposts,
            include_without_media: target.include_without_media,
            since: None,
            until: None,
            limit: Some(config.max_tweets_per_run),
            media_kind: target.media_kind.clone(),
            tags: target.tags.clone(),
        };
        let early_stop = if is_backfill {
            let scan_cap = (known_tweet_ids.len() as u32)
                .saturating_add(config.max_tweets_per_run.saturating_mul(2))
                .clamp(1, 2_000);
            WatchEarlyStopPlan {
                stop_after_tweet_id: None,
                stop_before_created_at: None,
                known_tweet_ids,
                consecutive_known_stop: None,
                max_candidates: Some(scan_cap),
                max_new_candidates: Some(config.max_tweets_per_run.max(1)),
            }
        } else {
            WatchEarlyStopPlan {
                stop_after_tweet_id: None,
                stop_before_created_at: None,
                known_tweet_ids,
                consecutive_known_stop: Some(DEFAULT_BOOKMARKS_CONSECUTIVE_KNOWN_STOP),
                max_candidates,
                max_new_candidates: None,
            }
        };
        return (filters, early_stop);
    }

    let since = compute_since_cutoff(
        target.last_checked_at.as_deref(),
        config.lookback_buffer_minutes,
    );
    let filters = BatchFilters {
        include_reposts: target.include_reposts,
        include_without_media: target.include_without_media,
        since: since.clone(),
        until: None,
        limit: Some(config.max_tweets_per_run),
        media_kind: target.media_kind.clone(),
        tags: target.tags.clone(),
    };
    let early_stop = WatchEarlyStopPlan {
        stop_after_tweet_id: target.last_seen_tweet_id.clone(),
        stop_before_created_at: since,
        known_tweet_ids: Vec::new(),
        consecutive_known_stop: None,
        max_candidates,
        max_new_candidates: None,
    };
    (filters, early_stop)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WatchRunOutcome {
    Succeeded {
        batch_id: Option<String>,
        discovered_count: u64,
        new_enqueued_count: u64,
        created_count: u64,
        reused_count: u64,
        skipped_count: u64,
        filtered_limit_count: u64,
        stop_reason: Option<String>,
        discovery_stats: Option<xarchive_protocol::DiscoveryStats>,
        latest_tweet_id: Option<String>,
    },
    Failed {
        batch_id: Option<String>,
        error_code: Option<String>,
        error_message: String,
    },
}

pub trait WatchRunner: Send + Sync {
    fn execute_target(
        &self,
        database: &Database,
        target: &WatchTargetRecord,
        config: &WatchConfig,
        cancellation: &CancellationToken,
    ) -> WatchRunOutcome;
}

pub struct ProductionWatchRunner {
    app: AppHandle,
}

impl ProductionWatchRunner {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

struct RuntimeExecutionSnapshot {
    database_path: std::path::PathBuf,
    files: FileStore,
    service: crate::executor::ArchiveApplicationService,
    sidecar_program: String,
    sidecar_args: Vec<String>,
    sidecar_env: Vec<(String, String)>,
    sidecar_env_remove: Vec<String>,
    discovery_timeout: Duration,
    use_aria2: bool,
    aria2_program: Option<String>,
    gallery_dl_program: Option<String>,
    download_setup_required: bool,
}

impl ProductionWatchRunner {
    fn snapshot_runtime(&self) -> Result<RuntimeExecutionSnapshot, String> {
        let state_mutex = self.app.state::<Mutex<RuntimeState>>();
        let ws_session = {
            let state = state_mutex
                .lock()
                .map_err(|_| "runtime state lock poisoned".to_owned())?;
            state
                .websocket_server
                .as_ref()
                .map(|server| server.session.clone())
        };
        if let Some(session) = ws_session {
            let _ = session.request_live_cookies(Duration::from_millis(1500));
        }
        let state = state_mutex
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        let paths = crate::portable::PortablePaths::from_root(state.portable_root.clone());
        let program =
            crate::portable::resolve_config_path(&paths.root, &state.config.sidecar.worker);
        if !program.is_file() {
            return Err("XArchive Sidecar worker was not found".to_owned());
        }
        let files = FileStore::with_staging_root(
            state.download_root.clone(),
            state.cache_root.join("staging"),
        )
        .map_err(|error| error.to_string())?;
        Ok(RuntimeExecutionSnapshot {
            database_path: state.executor.database_path().to_path_buf(),
            files,
            service: state.executor.service(),
            sidecar_program: program.display().to_string(),
            sidecar_args: crate::runtime::sidecar_runtime_args(&paths.root, &state.config),
            sidecar_env: state.config.network.sidecar_env(),
            sidecar_env_remove: state.config.network.sidecar_env_remove(),
            discovery_timeout: Duration::from_secs(
                state.config.network.discovery_timeout_seconds.max(1),
            ),
            use_aria2: state.config.download.use_aria2,
            aria2_program: state.executor.aria2_program().map(str::to_owned),
            gallery_dl_program: state.executor.gallery_dl_program().map(str::to_owned),
            download_setup_required: state.download_setup_required,
        })
    }
}

impl WatchRunner for ProductionWatchRunner {
    fn execute_target(
        &self,
        database: &Database,
        target: &WatchTargetRecord,
        config: &WatchConfig,
        cancellation: &CancellationToken,
    ) -> WatchRunOutcome {
        let snapshot = match self.snapshot_runtime() {
            Ok(snapshot) => snapshot,
            Err(message) => {
                return WatchRunOutcome::Failed {
                    batch_id: None,
                    error_code: Some("WATCH_RUNTIME_UNAVAILABLE".to_owned()),
                    error_message: message,
                };
            }
        };
        if snapshot.download_setup_required {
            return WatchRunOutcome::Failed {
                batch_id: None,
                error_code: Some("DOWNLOAD_SETUP_REQUIRED".to_owned()),
                error_message: "尚未配置下载目录，无法执行定时巡检。".to_owned(),
            };
        }

        let batch_id = format!(
            "watch-{}-{}",
            target.username,
            crate::runtime::timestamp_marker()
        );
        let (filters, early_stop) = build_watch_discovery_plan(database, target, config);
        let filters_json = match filters.to_json() {
            Ok(json) => json,
            Err(error) => {
                return WatchRunOutcome::Failed {
                    batch_id: None,
                    error_code: Some("WATCH_FILTERS_INVALID".to_owned()),
                    error_message: error,
                };
            }
        };
        let output_settings = match read_output_settings(database) {
            Ok(settings) => settings,
            Err(error) => {
                return WatchRunOutcome::Failed {
                    batch_id: None,
                    error_code: Some("WATCH_OUTPUT_SETTINGS_ERROR".to_owned()),
                    error_message: error,
                };
            }
        };
        if let Err(error) = validate_output_settings(&output_settings) {
            return WatchRunOutcome::Failed {
                batch_id: None,
                error_code: Some("WATCH_OUTPUT_SETTINGS_ERROR".to_owned()),
                error_message: error,
            };
        }
        let tool_compatibility = if snapshot.use_aria2 {
            let aria2 = match snapshot
                .aria2_program
                .as_deref()
                .map(|p| crate::production::resolved_tool_version(p, &["--version"]))
                .transpose()
            {
                Ok(version) => version,
                Err(error) => {
                    return WatchRunOutcome::Failed {
                        batch_id: None,
                        error_code: Some("TOOL_VERSION_ERROR".to_owned()),
                        error_message: error,
                    };
                }
            };
            crate::executor::ToolCompatibility {
                aria2,
                gallery_dl: None,
            }
        } else {
            let gallery_dl = match snapshot
                .gallery_dl_program
                .as_deref()
                .map(|p| crate::production::resolved_tool_version(p, &["--version"]))
                .transpose()
            {
                Ok(version) => version,
                Err(error) => {
                    return WatchRunOutcome::Failed {
                        batch_id: None,
                        error_code: Some("TOOL_VERSION_ERROR".to_owned()),
                        error_message: error,
                    };
                }
            };
            crate::executor::ToolCompatibility {
                aria2: None,
                gallery_dl,
            }
        };
        let downloader_arguments_json = match read_downloader_settings(database)
            .and_then(|settings| {
                snapshot_downloader_settings(&settings, snapshot.use_aria2, tool_compatibility)
            })
            .and_then(|snap| serde_json::to_string(&snap).map_err(|e| e.to_string()))
        {
            Ok(json) => json,
            Err(error) => {
                return WatchRunOutcome::Failed {
                    batch_id: None,
                    error_code: Some("WATCH_DOWNLOADER_SETTINGS_ERROR".to_owned()),
                    error_message: error,
                };
            }
        };

        let batch_record = CreateAccountBatch {
            id: &batch_id,
            username: &target.username,
            profile_url: &target.profile_url,
            browser: target.browser.as_deref(),
            profile: target.profile.as_deref(),
            filters_json: &filters_json,
            output_settings: &output_settings,
            downloader_arguments_json: &downloader_arguments_json,
        };
        let create_result = match crate::executor::MetadataOutputSettings::read(database) {
            Ok(Some(metadata_settings)) => {
                let snapshot_json =
                    serde_json::json!({"schema_version":4,"settings":metadata_settings})
                        .to_string();
                database.create_account_batch_with_metadata_snapshot(batch_record, &snapshot_json)
            }
            Ok(None) => database.create_account_batch(batch_record),
            Err(error) => {
                return WatchRunOutcome::Failed {
                    batch_id: None,
                    error_code: Some("WATCH_METADATA_SETTINGS_ERROR".to_owned()),
                    error_message: error,
                };
            }
        };
        if let Err(error) = create_result {
            return WatchRunOutcome::Failed {
                batch_id: None,
                error_code: Some("WATCH_BATCH_CREATE_FAILED".to_owned()),
                error_message: error.to_string(),
            };
        }

        let batch = match database.account_batch(&batch_id) {
            Ok(Some(batch)) => batch,
            Ok(None) => {
                return WatchRunOutcome::Failed {
                    batch_id: Some(batch_id),
                    error_code: Some("WATCH_BATCH_MISSING".to_owned()),
                    error_message: "created watch batch could not be read".to_owned(),
                };
            }
            Err(error) => {
                return WatchRunOutcome::Failed {
                    batch_id: Some(batch_id),
                    error_code: Some("WATCH_STORAGE_ERROR".to_owned()),
                    error_message: error.to_string(),
                };
            }
        };

        let arg_refs = snapshot
            .sidecar_args
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>();
        let mut supervisor = match SidecarSupervisor::spawn_ready_v2_with_environment(
            &snapshot.sidecar_program,
            &arg_refs,
            &xarchive_sidecar_supervisor::ChildProcessEnvironment::new(
                snapshot.sidecar_env,
                snapshot.sidecar_env_remove,
            ),
            Duration::from_secs(5),
        ) {
            Ok(supervisor) => supervisor,
            Err(error) => {
                let message = error.to_string();
                let _ = database.set_account_batch_error(
                    &batch_id,
                    Some("SIDECAR_START_FAILED"),
                    Some(&message),
                );
                let _ = database.set_account_batch_discovery_state(&batch_id, "FAILED");
                let _ = database.set_account_batch_state(&batch_id, "FAILED");
                return WatchRunOutcome::Failed {
                    batch_id: Some(batch_id),
                    error_code: Some("SIDECAR_START_FAILED".to_owned()),
                    error_message: message,
                };
            }
        };

        let mut request = discovery_request(&batch);
        let known_ids_count = early_stop.known_tweet_ids.len();
        request.stop_after_tweet_id = early_stop.stop_after_tweet_id;
        request.stop_before_created_at = early_stop.stop_before_created_at;
        request.known_tweet_ids = early_stop.known_tweet_ids;
        request.consecutive_known_stop = early_stop.consecutive_known_stop;
        request.max_candidates = early_stop.max_candidates;
        request.max_new_candidates = early_stop.max_new_candidates;
        let discovery = match run_account_discovery(
            database,
            &mut supervisor,
            &request,
            cancellation,
            snapshot.discovery_timeout,
        ) {
            Ok(summary) => summary,
            Err(error) => {
                let batch_after = database.account_batch(&batch_id).ok().flatten();
                let error_code = batch_after
                    .as_ref()
                    .and_then(|b| b.last_error_code.clone())
                    .or_else(|| Some("DISCOVERY_FAILED".to_owned()));
                let error_message = batch_after
                    .and_then(|b| b.last_error_message)
                    .unwrap_or(error);
                return WatchRunOutcome::Failed {
                    batch_id: Some(batch_id),
                    error_code,
                    error_message,
                };
            }
        };
        drop(supervisor);

        crate::runtime_cookies::diagnostic_log(
            crate::config::LogLevel::Info,
            &crate::batch::format_discovery_stats_summary(
                &batch_id,
                discovery.candidates_found,
                discovery.stats.as_ref(),
            ),
        );
        if discovery.candidates_found == 0
            && let Some(abnormal_code) =
                crate::batch::abnormal_empty_stop_reason(discovery.stats.as_ref())
        {
            let message = format!("watch discovery produced 0 candidates due to {abnormal_code}");
            let _ =
                database.set_account_batch_error(&batch_id, Some(abnormal_code), Some(&message));
            let _ = database.set_account_batch_discovery_state(&batch_id, "FAILED");
            let _ = database.set_account_batch_state(&batch_id, "FAILED");
            return WatchRunOutcome::Failed {
                batch_id: Some(batch_id),
                error_code: Some(abnormal_code.to_owned()),
                error_message: message,
            };
        }

        let mut latest_tweet_id: Option<String> = None;
        if target.source_type != WATCH_SOURCE_BOOKMARKS
            && let Ok(candidates) = database.list_batch_candidates(&batch_id, None, 512)
        {
            for candidate in &candidates {
                latest_tweet_id =
                    pick_newer_tweet_id(latest_tweet_id.as_deref(), Some(&candidate.tweet_id));
            }
        }

        let dispatch_limit = config.max_tweets_per_run.max(1);
        let pass = match dispatch_batch_pass(
            database,
            &snapshot.files,
            &snapshot.service,
            &snapshot.database_path,
            &batch_id,
            dispatch_limit,
        ) {
            Ok(pass) => pass,
            Err(error) => {
                let _ = database.set_account_batch_error(
                    &batch_id,
                    Some("BATCH_DISPATCH_FAILED"),
                    Some(&error),
                );
                let _ = database.set_account_batch_state(&batch_id, "FAILED");
                return WatchRunOutcome::Failed {
                    batch_id: Some(batch_id),
                    error_code: Some("BATCH_DISPATCH_FAILED".to_owned()),
                    error_message: error,
                };
            }
        };

        // Mark watch batch completed once new candidates have been handed off to
        // the durable executor queue so it does not stay ACTIVE forever.
        if !pass.completed {
            let _ = database.set_account_batch_state(&batch_id, "COMPLETED");
        }

        crate::runtime_cookies::diagnostic_log(
            crate::config::LogLevel::Info,
            &format_watch_dispatch_summary(
                &batch_id,
                &target.source_type,
                known_ids_count,
                discovery.candidates_found,
                discovery.stats.as_ref(),
                &pass,
            ),
        );

        let stop_reason = discovery.stats.as_ref().map(|s| s.stop_reason.clone());
        WatchRunOutcome::Succeeded {
            batch_id: Some(batch_id),
            discovered_count: discovery.candidates_found,
            new_enqueued_count: pass.created,
            created_count: pass.created,
            reused_count: pass.reused,
            skipped_count: pass.skipped,
            filtered_limit_count: pass.filtered_limit_count,
            stop_reason,
            discovery_stats: discovery.stats,
            latest_tweet_id,
        }
    }
}

pub(crate) fn format_watch_dispatch_summary(
    batch_id: &str,
    source_type: &str,
    known_ids_count: usize,
    discovered_count: u64,
    stats: Option<&xarchive_protocol::DiscoveryStats>,
    pass: &crate::batch::BatchDispatchPass,
) -> String {
    let stop_reason = stats
        .map(|entry| entry.stop_reason.as_str())
        .unwrap_or("UNKNOWN");
    format!(
        "watch_dispatch_summary: batch_id={batch_id}, source_type={source_type}, known_ids_count={known_ids_count}, discovered_count={discovered_count}, stop_reason={stop_reason}, submitted_count={}, created_count={}, reused_count={}, skipped_count={}, filtered_limit_count={}",
        pass.submitted, pass.created, pass.reused, pass.skipped, pass.filtered_limit_count
    )
}
