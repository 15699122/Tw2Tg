//! Single-flight background Watch scheduler with jitter, exponential backoff,
//! queue pause cooperation, manual trigger support, and graceful shutdown.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use tauri::{AppHandle, Emitter};
use xarchive_storage::{
    Database, NewWatchRun, WATCH_BACKFILL_ACTIVE, WATCH_BACKFILL_COMPLETED, WATCH_SOURCE_BOOKMARKS,
    WatchTargetRecord, WatchTargetRunUpdate,
};

use crate::clock::{Clock, SystemClock};
use crate::config::WatchConfig;
use crate::executor::{CancellationToken, QueuePauseState};

use super::policy::{
    PAUSED_REASON_AUTH_REQUIRED, PAUSED_REASON_MAX_FAILURES, QUEUE_PAUSED_DEFER_MINUTES,
    WatchErrorClass, add_seconds_iso, classify_watch_error, compute_backoff_minutes,
    compute_next_interval_seconds, random_jitter_unit,
};
use super::runner::{ProductionWatchRunner, WatchRunOutcome, WatchRunner};
use super::{
    TriggerWatchNowResult, WATCH_RUN_COMPLETED_EVENT, WATCH_STATUS_CHANGED_EVENT, WatchRunEvent,
    WatchRuntimeStatus,
};

const DEFAULT_TICK_INTERVAL: Duration = Duration::from_secs(15);

pub trait WatchEventSink: Send + Sync {
    fn emit_status_changed(&self, status: &WatchRuntimeStatus);
    fn emit_run_completed(&self, event: &WatchRunEvent);
}

pub struct TauriWatchEventSink {
    app: AppHandle,
}

impl TauriWatchEventSink {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl WatchEventSink for TauriWatchEventSink {
    fn emit_status_changed(&self, status: &WatchRuntimeStatus) {
        let _ = self.app.emit(WATCH_STATUS_CHANGED_EVENT, status.clone());
    }

    fn emit_run_completed(&self, event: &WatchRunEvent) {
        let _ = self.app.emit(WATCH_RUN_COMPLETED_EVENT, event.clone());
    }
}

pub trait QueuePauseProbe: Send + Sync {
    fn current(&self) -> QueuePauseState;
}

pub struct ExecutorQueuePauseProbe;

impl QueuePauseProbe for ExecutorQueuePauseProbe {
    fn current(&self) -> QueuePauseState {
        crate::executor::current_queue_pause_state()
    }
}

pub trait JitterSource: Send + Sync {
    fn sample_unit_signed(&self) -> f64;
}

pub struct RandomJitterSource;

impl JitterSource for RandomJitterSource {
    fn sample_unit_signed(&self) -> f64 {
        random_jitter_unit()
    }
}

#[derive(Clone, Copy, Debug)]
enum WakeSignal {
    PollNow,
    Stop,
}

struct SchedulerShared {
    config: WatchConfig,
    active_target_id: Option<String>,
    active_username: Option<String>,
    last_run_at: Option<String>,
}

struct InFlightGuard {
    in_flight: Arc<AtomicBool>,
    shared: Arc<Mutex<SchedulerShared>>,
}

impl Drop for InFlightGuard {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.shared.lock() {
            guard.active_target_id = None;
            guard.active_username = None;
        }
        self.in_flight.store(false, Ordering::SeqCst);
    }
}

pub struct WatchScheduler {
    database_path: PathBuf,
    shared: Arc<Mutex<SchedulerShared>>,
    in_flight: Arc<AtomicBool>,
    stopping: Arc<AtomicBool>,
    cancellation: CancellationToken,
    wake: Mutex<Option<mpsc::SyncSender<WakeSignal>>>,
    thread: Mutex<Option<JoinHandle<()>>>,
    runner: Arc<dyn WatchRunner>,
    event_sink: Arc<dyn WatchEventSink>,
    queue_pause: Arc<dyn QueuePauseProbe>,
    clock: Arc<dyn Clock + Send + Sync>,
    jitter: Arc<dyn JitterSource>,
    tick_interval: Duration,
}

impl WatchScheduler {
    pub fn new_production(app: AppHandle, config: WatchConfig, database_path: PathBuf) -> Self {
        Self::new_with_deps(
            config,
            database_path,
            Arc::new(ProductionWatchRunner::new(app.clone())),
            Arc::new(TauriWatchEventSink::new(app)),
            Arc::new(ExecutorQueuePauseProbe),
            Arc::new(SystemClock),
            Arc::new(RandomJitterSource),
            DEFAULT_TICK_INTERVAL,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new_with_deps(
        config: WatchConfig,
        database_path: PathBuf,
        runner: Arc<dyn WatchRunner>,
        event_sink: Arc<dyn WatchEventSink>,
        queue_pause: Arc<dyn QueuePauseProbe>,
        clock: Arc<dyn Clock + Send + Sync>,
        jitter: Arc<dyn JitterSource>,
        tick_interval: Duration,
    ) -> Self {
        Self {
            database_path,
            shared: Arc::new(Mutex::new(SchedulerShared {
                config,
                active_target_id: None,
                active_username: None,
                last_run_at: None,
            })),
            in_flight: Arc::new(AtomicBool::new(false)),
            stopping: Arc::new(AtomicBool::new(false)),
            cancellation: CancellationToken::new(),
            wake: Mutex::new(None),
            thread: Mutex::new(None),
            runner,
            event_sink,
            queue_pause,
            clock,
            jitter,
            tick_interval,
        }
    }

    pub fn config(&self) -> WatchConfig {
        self.shared
            .lock()
            .map(|guard| guard.config.clone())
            .unwrap_or_default()
    }

    pub fn status(&self) -> WatchRuntimeStatus {
        let (config, active_target_id, active_username, last_run_at) = self
            .shared
            .lock()
            .map(|guard| {
                (
                    guard.config.clone(),
                    guard.active_target_id.clone(),
                    guard.active_username.clone(),
                    guard.last_run_at.clone(),
                )
            })
            .unwrap_or_else(|_| (WatchConfig::default(), None, None, None));

        let queue_state = self.queue_pause.current();
        let (next_run_at, next_target_username) = self.peek_next_scheduled_target();
        let state = if active_target_id.is_some() {
            "running"
        } else if !config.enabled {
            "disabled"
        } else if queue_state.paused {
            "queue_paused"
        } else {
            "idle"
        };

        WatchRuntimeStatus {
            enabled: config.enabled,
            state: state.to_owned(),
            active_target_id,
            active_username,
            queue_paused: queue_state.paused,
            queue_pause_reason: queue_state.reason,
            next_run_at,
            next_target_username,
            last_run_at,
            config,
        }
    }

    fn peek_next_scheduled_target(&self) -> (Option<String>, Option<String>) {
        let Ok(database) = Database::open(&self.database_path) else {
            return (None, None);
        };
        let Ok(targets) = database.list_watch_targets() else {
            return (None, None);
        };
        let mut earliest: Option<(String, String)> = None;
        for target in targets.into_iter().filter(|t| t.enabled) {
            let Some(next) = target.next_run_at else {
                return (Some(self.clock.now_iso()), Some(target.username));
            };
            match &earliest {
                Some((best_time, _)) if &next >= best_time => {}
                _ => earliest = Some((next, target.username)),
            }
        }
        match earliest {
            Some((time, username)) => (Some(time), Some(username)),
            None => (None, None),
        }
    }

    pub fn start_if_enabled(&self) {
        if self.config().enabled {
            self.ensure_thread_running(true);
        }
        self.emit_status();
    }

    pub fn update_config(&self, config: WatchConfig) -> WatchRuntimeStatus {
        let enabled = config.enabled;
        if let Ok(mut guard) = self.shared.lock() {
            guard.config = config;
        }
        if enabled {
            self.ensure_thread_running(false);
            self.wake_loop();
        } else {
            self.stop_thread_only();
        }
        let status = self.status();
        self.event_sink.emit_status_changed(&status);
        status
    }

    pub fn wake_loop(&self) {
        if let Ok(guard) = self.wake.lock()
            && let Some(tx) = guard.as_ref()
        {
            let _ = tx.try_send(WakeSignal::PollNow);
        }
    }

    pub fn stop(&self) {
        self.cancellation.cancel();
        self.stop_thread_only();
    }

    fn stop_thread_only(&self) {
        self.stopping.store(true, Ordering::SeqCst);
        if let Ok(mut guard) = self.wake.lock()
            && let Some(tx) = guard.take()
        {
            let _ = tx.try_send(WakeSignal::Stop);
        }
        if let Ok(mut guard) = self.thread.lock()
            && let Some(handle) = guard.take()
        {
            let _ = handle.join();
        }
    }

    fn ensure_thread_running(&self, apply_startup_delay: bool) {
        let mut thread_guard = match self.thread.lock() {
            Ok(guard) => guard,
            Err(_) => return,
        };
        if thread_guard.is_some() {
            return;
        }
        self.stopping.store(false, Ordering::SeqCst);
        let (tx, rx) = mpsc::sync_channel::<WakeSignal>(8);
        if let Ok(mut wake_guard) = self.wake.lock() {
            *wake_guard = Some(tx);
        }

        let database_path = self.database_path.clone();
        let shared = self.shared.clone();
        let in_flight = self.in_flight.clone();
        let stopping = self.stopping.clone();
        let cancellation = self.cancellation.clone();
        let runner = self.runner.clone();
        let event_sink = self.event_sink.clone();
        let queue_pause = self.queue_pause.clone();
        let clock = self.clock.clone();
        let jitter = self.jitter.clone();
        let tick_interval = self.tick_interval;

        if let Ok(handle) = thread::Builder::new()
            .name("xarchive-watch-scheduler".to_owned())
            .spawn(move || {
                if apply_startup_delay {
                    let delay_secs = shared
                        .lock()
                        .map(|g| g.config.startup_delay_seconds)
                        .unwrap_or(90);
                    if delay_secs > 0 {
                        match rx.recv_timeout(Duration::from_secs(delay_secs)) {
                            Ok(WakeSignal::Stop) => return,
                            Err(mpsc::RecvTimeoutError::Disconnected) => return,
                            Ok(WakeSignal::PollNow) | Err(mpsc::RecvTimeoutError::Timeout) => {}
                        }
                    }
                }
                while !stopping.load(Ordering::SeqCst) && !cancellation.is_cancelled() {
                    let enabled = shared.lock().map(|g| g.config.enabled).unwrap_or(false);
                    if enabled {
                        let _ = run_due_tick_inner(
                            &database_path,
                            &shared,
                            &in_flight,
                            &cancellation,
                            runner.as_ref(),
                            event_sink.as_ref(),
                            queue_pause.as_ref(),
                            clock.as_ref(),
                            jitter.as_ref(),
                        );
                    }
                    match rx.recv_timeout(tick_interval) {
                        Ok(WakeSignal::Stop) => break,
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                        Ok(WakeSignal::PollNow) | Err(mpsc::RecvTimeoutError::Timeout) => {}
                    }
                }
            })
        {
            *thread_guard = Some(handle);
        }
    }

    /// Run one due target synchronously (used by tests).
    #[cfg(test)]
    pub fn poll_due_once(&self) -> Result<Option<WatchRunEvent>, String> {
        if !self.config().enabled {
            return Ok(None);
        }
        run_due_tick_inner(
            &self.database_path,
            &self.shared,
            &self.in_flight,
            &self.cancellation,
            self.runner.as_ref(),
            self.event_sink.as_ref(),
            self.queue_pause.as_ref(),
            self.clock.as_ref(),
            self.jitter.as_ref(),
        )
    }

    /// Manually trigger a specific target immediately. Permitted even when
    /// global `watch.enabled == false`, subject only to single-flight and
    /// download-queue rate-limit pause constraints.
    pub fn trigger_target_now(&self, target_id: &str) -> Result<TriggerWatchNowResult, String> {
        let database = Database::open(&self.database_path).map_err(|e| e.to_string())?;
        let Some(target) = database
            .get_watch_target(target_id)
            .map_err(|e| e.to_string())?
        else {
            return Err(format!("未找到监控目标：{target_id}"));
        };

        let queue_state = self.queue_pause.current();
        if queue_state.paused {
            return Ok(TriggerWatchNowResult {
                accepted: false,
                reason: Some("下载队列因限流已暂停，请先恢复队列后再巡检。".to_owned()),
                target_id: target.id,
                username: target.username,
                run_event: None,
            });
        }

        let Some(guard) = acquire_single_flight(&self.in_flight, &self.shared, &target) else {
            return Ok(TriggerWatchNowResult {
                accepted: false,
                reason: Some("已有巡检任务正在执行，请稍后再试。".to_owned()),
                target_id: target.id,
                username: target.username,
                run_event: None,
            });
        };

        self.emit_status();
        let config = self.config();
        let event = execute_locked_target(
            &database,
            &target,
            &config,
            "manual",
            &self.shared,
            &self.cancellation,
            self.runner.as_ref(),
            self.clock.as_ref(),
            self.jitter.as_ref(),
        )?;
        drop(guard);

        self.event_sink.emit_run_completed(&event);
        self.emit_status();

        Ok(TriggerWatchNowResult {
            accepted: true,
            reason: None,
            target_id: target.id,
            username: target.username,
            run_event: Some(event),
        })
    }

    pub fn emit_status(&self) {
        let status = self.status();
        self.event_sink.emit_status_changed(&status);
    }

    /// Compute the initial `next_run_at` for a newly created/re-enabled target.
    pub fn initial_next_run_at(&self, interval_minutes: u32) -> String {
        let now = self.clock.now_iso();
        let cfg = self.config();
        let secs = compute_next_interval_seconds(
            interval_minutes,
            cfg.jitter_ratio_percent,
            self.jitter.sample_unit_signed(),
        );
        add_seconds_iso(&now, secs)
    }
}

fn acquire_single_flight(
    in_flight: &Arc<AtomicBool>,
    shared: &Arc<Mutex<SchedulerShared>>,
    target: &WatchTargetRecord,
) -> Option<InFlightGuard> {
    if in_flight
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return None;
    }
    if let Ok(mut guard) = shared.lock() {
        guard.active_target_id = Some(target.id.clone());
        guard.active_username = Some(target.username.clone());
    }
    Some(InFlightGuard {
        in_flight: in_flight.clone(),
        shared: shared.clone(),
    })
}

#[allow(clippy::too_many_arguments)]
fn run_due_tick_inner(
    database_path: &PathBuf,
    shared: &Arc<Mutex<SchedulerShared>>,
    in_flight: &Arc<AtomicBool>,
    cancellation: &CancellationToken,
    runner: &dyn WatchRunner,
    event_sink: &dyn WatchEventSink,
    queue_pause: &dyn QueuePauseProbe,
    clock: &dyn Clock,
    jitter: &dyn JitterSource,
) -> Result<Option<WatchRunEvent>, String> {
    let database = Database::open(database_path).map_err(|e| e.to_string())?;
    let now = clock.now_iso();
    let due = database
        .list_due_watch_targets(&now, 1)
        .map_err(|e| e.to_string())?;
    let Some(target) = due.into_iter().next() else {
        return Ok(None);
    };

    let Some(guard) = acquire_single_flight(in_flight, shared, &target) else {
        return Ok(None);
    };

    let config = shared.lock().map(|g| g.config.clone()).unwrap_or_default();

    let queue_state = queue_pause.current();
    if queue_state.paused {
        let next_run_at = add_seconds_iso(&now, i64::from(QUEUE_PAUSED_DEFER_MINUTES) * 60);
        let _ = database.apply_watch_target_run_update(
            &target.id,
            &WatchTargetRunUpdate::Deferred {
                next_run_at,
                updated_at: now.clone(),
            },
        );
        let _ = database.record_watch_run(&NewWatchRun {
            target_id: target.id.clone(),
            batch_id: None,
            trigger_kind: "scheduled".to_owned(),
            status: "SKIPPED_QUEUE_PAUSED".to_owned(),
            discovered_count: 0,
            new_enqueued_count: 0,
            created_count: 0,
            reused_count: 0,
            skipped_count: 0,
            stop_reason: None,
            raw_records: None,
            parsed_records: None,
            rejected_records: None,
            filtered_records: None,
            error_code: None,
            error_message: queue_state.reason.clone(),
            started_at: now.clone(),
            finished_at: now.clone(),
        });
        drop(guard);
        let status = build_status_snapshot(database_path, shared, queue_pause, clock);
        event_sink.emit_status_changed(&status);
        return Ok(Some(WatchRunEvent {
            target_id: target.id,
            source_type: target.source_type,
            username: target.username,
            batch_id: None,
            trigger_kind: "scheduled".to_owned(),
            status: "SKIPPED_QUEUE_PAUSED".to_owned(),
            discovered_count: 0,
            new_enqueued: 0,
            error_code: None,
            error_message: queue_state.reason,
            needs_attention: false,
            finished_at: now,
        }));
    }

    let running_status = build_status_snapshot(database_path, shared, queue_pause, clock);
    event_sink.emit_status_changed(&running_status);

    let event = execute_locked_target(
        &database,
        &target,
        &config,
        "scheduled",
        shared,
        cancellation,
        runner,
        clock,
        jitter,
    )?;
    drop(guard);

    event_sink.emit_run_completed(&event);
    let final_status = build_status_snapshot(database_path, shared, queue_pause, clock);
    event_sink.emit_status_changed(&final_status);
    Ok(Some(event))
}

#[allow(clippy::too_many_arguments)]
fn execute_locked_target(
    database: &Database,
    target: &WatchTargetRecord,
    config: &WatchConfig,
    trigger_kind: &str,
    shared: &Arc<Mutex<SchedulerShared>>,
    cancellation: &CancellationToken,
    runner: &dyn WatchRunner,
    clock: &dyn Clock,
    jitter: &dyn JitterSource,
) -> Result<WatchRunEvent, String> {
    let run_started_at = clock.now_iso();
    let outcome = runner.execute_target(database, target, config, cancellation);
    let finished_at = clock.now_iso();

    if let Ok(mut guard) = shared.lock() {
        guard.last_run_at = Some(finished_at.clone());
    }

    match outcome {
        WatchRunOutcome::Succeeded {
            batch_id,
            discovered_count,
            new_enqueued_count,
            created_count,
            reused_count,
            skipped_count,
            filtered_limit_count,
            stop_reason,
            discovery_stats,
            latest_tweet_id,
        } => {
            let delay = compute_next_interval_seconds(
                target.interval_minutes,
                config.jitter_ratio_percent,
                jitter.sample_unit_signed(),
            );
            let next_run_at = add_seconds_iso(&finished_at, delay);
            let next_backfill_mode = if target.source_type == WATCH_SOURCE_BOOKMARKS
                && target.backfill_mode == WATCH_BACKFILL_ACTIVE
                && filtered_limit_count == 0
                && matches!(
                    stop_reason.as_deref(),
                    Some("SOURCE_EXHAUSTED" | "EMPTY_SOURCE")
                ) {
                Some(WATCH_BACKFILL_COMPLETED.to_owned())
            } else {
                None
            };
            database
                .apply_watch_target_run_update(
                    &target.id,
                    &WatchTargetRunUpdate::Succeeded {
                        last_checked_at: run_started_at.clone(),
                        latest_tweet_id,
                        next_run_at,
                        new_enqueued_count,
                        batch_id: batch_id.clone(),
                        stop_reason: stop_reason.clone(),
                        backfill_mode: next_backfill_mode,
                        updated_at: finished_at.clone(),
                    },
                )
                .map_err(|e| e.to_string())?;
            database
                .record_watch_run(&NewWatchRun {
                    target_id: target.id.clone(),
                    batch_id: batch_id.clone(),
                    trigger_kind: trigger_kind.to_owned(),
                    status: "SUCCEEDED".to_owned(),
                    discovered_count,
                    new_enqueued_count,
                    created_count,
                    reused_count,
                    skipped_count,
                    stop_reason,
                    raw_records: discovery_stats.as_ref().map(|s| s.raw_records),
                    parsed_records: discovery_stats.as_ref().map(|s| s.parsed_records),
                    rejected_records: discovery_stats.as_ref().map(|s| s.rejected_records),
                    filtered_records: discovery_stats.as_ref().map(|s| s.filtered_records),
                    error_code: None,
                    error_message: None,
                    started_at: run_started_at,
                    finished_at: finished_at.clone(),
                })
                .map_err(|e| e.to_string())?;
            Ok(WatchRunEvent {
                target_id: target.id.clone(),
                source_type: target.source_type.clone(),
                username: target.username.clone(),
                batch_id,
                trigger_kind: trigger_kind.to_owned(),
                status: "SUCCEEDED".to_owned(),
                discovered_count,
                new_enqueued: new_enqueued_count,
                error_code: None,
                error_message: None,
                needs_attention: false,
                finished_at,
            })
        }
        WatchRunOutcome::Failed {
            batch_id,
            error_code,
            error_message,
        } => {
            let class = classify_watch_error(error_code.as_deref(), Some(&error_message));
            let next_failures = target.consecutive_failures.saturating_add(1);
            let (status_label, disable_target, paused_reason, next_run_at, needs_attention) =
                match class {
                    WatchErrorClass::AuthRequired => (
                        "AUTH_PAUSED",
                        true,
                        Some(PAUSED_REASON_AUTH_REQUIRED.to_owned()),
                        None,
                        true,
                    ),
                    WatchErrorClass::RateLimited | WatchErrorClass::Transient => {
                        let threshold_reached = next_failures >= config.max_consecutive_failures;
                        let status_str = if class == WatchErrorClass::RateLimited {
                            "RATE_LIMITED"
                        } else {
                            "FAILED"
                        };
                        if threshold_reached {
                            (
                                status_str,
                                true,
                                Some(PAUSED_REASON_MAX_FAILURES.to_owned()),
                                None,
                                true,
                            )
                        } else {
                            let backoff_mins =
                                compute_backoff_minutes(config.backoff_base_minutes, next_failures);
                            (
                                status_str,
                                false,
                                None,
                                Some(add_seconds_iso(&finished_at, i64::from(backoff_mins) * 60)),
                                false,
                            )
                        }
                    }
                };

            let failed_stop_reason = error_code
                .as_deref()
                .filter(|code| {
                    matches!(
                        *code,
                        "AUTH_REQUIRED" | "RATE_LIMITED" | "EXTRACTOR_NO_OUTPUT" | "PARSE_FAILED"
                    )
                })
                .map(str::to_owned)
                .or_else(|| match class {
                    WatchErrorClass::AuthRequired => Some("AUTH_REQUIRED".to_owned()),
                    WatchErrorClass::RateLimited => Some("RATE_LIMITED".to_owned()),
                    WatchErrorClass::Transient => None,
                });

            database
                .apply_watch_target_run_update(
                    &target.id,
                    &WatchTargetRunUpdate::Failed {
                        consecutive_failures: next_failures,
                        paused_reason,
                        disable_target,
                        next_run_at,
                        error_code: error_code.clone(),
                        error_message: Some(error_message.clone()),
                        batch_id: batch_id.clone(),
                        stop_reason: failed_stop_reason.clone(),
                        updated_at: finished_at.clone(),
                    },
                )
                .map_err(|e| e.to_string())?;
            database
                .record_watch_run(&NewWatchRun {
                    target_id: target.id.clone(),
                    batch_id: batch_id.clone(),
                    trigger_kind: trigger_kind.to_owned(),
                    status: status_label.to_owned(),
                    discovered_count: 0,
                    new_enqueued_count: 0,
                    created_count: 0,
                    reused_count: 0,
                    skipped_count: 0,
                    stop_reason: failed_stop_reason,
                    raw_records: None,
                    parsed_records: None,
                    rejected_records: None,
                    filtered_records: None,
                    error_code: error_code.clone(),
                    error_message: Some(error_message.clone()),
                    started_at: run_started_at,
                    finished_at: finished_at.clone(),
                })
                .map_err(|e| e.to_string())?;

            Ok(WatchRunEvent {
                target_id: target.id.clone(),
                source_type: target.source_type.clone(),
                username: target.username.clone(),
                batch_id,
                trigger_kind: trigger_kind.to_owned(),
                status: status_label.to_owned(),
                discovered_count: 0,
                new_enqueued: 0,
                error_code,
                error_message: Some(error_message),
                needs_attention,
                finished_at,
            })
        }
    }
}

fn build_status_snapshot(
    database_path: &PathBuf,
    shared: &Arc<Mutex<SchedulerShared>>,
    queue_pause: &dyn QueuePauseProbe,
    clock: &dyn Clock,
) -> WatchRuntimeStatus {
    let (config, active_target_id, active_username, last_run_at) = shared
        .lock()
        .map(|g| {
            (
                g.config.clone(),
                g.active_target_id.clone(),
                g.active_username.clone(),
                g.last_run_at.clone(),
            )
        })
        .unwrap_or_else(|_| (WatchConfig::default(), None, None, None));
    let queue_state = queue_pause.current();
    let (next_run_at, next_target_username) = Database::open(database_path)
        .ok()
        .and_then(|db| db.list_watch_targets().ok())
        .map(|targets| {
            let mut earliest: Option<(String, String)> = None;
            for target in targets.into_iter().filter(|t| t.enabled) {
                let Some(next) = target.next_run_at else {
                    return (Some(clock.now_iso()), Some(target.username));
                };
                match &earliest {
                    Some((best, _)) if &next >= best => {}
                    _ => earliest = Some((next, target.username)),
                }
            }
            match earliest {
                Some((t, u)) => (Some(t), Some(u)),
                None => (None, None),
            }
        })
        .unwrap_or((None, None));
    let state = if active_target_id.is_some() {
        "running"
    } else if !config.enabled {
        "disabled"
    } else if queue_state.paused {
        "queue_paused"
    } else {
        "idle"
    };
    WatchRuntimeStatus {
        enabled: config.enabled,
        state: state.to_owned(),
        active_target_id,
        active_username,
        queue_paused: queue_state.paused,
        queue_pause_reason: queue_state.reason,
        next_run_at,
        next_target_username,
        last_run_at,
        config,
    }
}
