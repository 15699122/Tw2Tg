use std::fs;
use std::sync::Mutex;

use serde::Serialize;
use tauri::State;
use xarchive_workflow::maintenance::WorkspaceGuard;

use crate::RuntimeState;
use crate::executor::CancellationToken;

/// Redacted preview projection. Never carries candidate path values or secrets
/// to the frontend; only the derived revision, restart flag and preserved notes.
#[derive(Serialize)]
pub(crate) struct ConfigurationExchangePreviewResponse {
    pub revision: String,
    pub restart_required: bool,
    pub preserved: Vec<String>,
    pub has_telegram_bot_token: bool,
}

#[derive(Serialize)]
pub(crate) struct ConfigurationExchangeApplyResponse {
    pub revision: String,
    pub restart_required: bool,
    pub preserved: Vec<String>,
    pub telegram_token_imported: bool,
    pub telegram_token_note: Option<String>,
}

#[tauri::command]
pub(crate) fn export_configuration_exchange(
    state: State<'_, Mutex<RuntimeState>>,
    include_secrets: Option<bool>,
) -> Result<String, String> {
    let state = state.lock().map_err(|_| "runtime state lock poisoned")?;
    let token = if include_secrets.unwrap_or(false) {
        crate::commands::migration_secrets::read_active_telegram_bot_token(&state)?
    } else {
        None
    };
    crate::config::ConfigurationExchange::export_with_secrets(&state.config, token)
}

#[tauri::command]
pub(crate) fn preview_configuration_exchange(
    state: State<'_, Mutex<RuntimeState>>,
    document: String,
) -> Result<ConfigurationExchangePreviewResponse, String> {
    let exchange = crate::config::ConfigurationExchange::parse(&document)?;
    let state = state.lock().map_err(|_| "runtime state lock poisoned")?;
    let paths = crate::portable::PortablePaths::from_root(state.portable_root.clone());
    let bytes = fs::read(&paths.config_file).ok();
    let preview = exchange.preview(&state.config, &paths.root, bytes.as_deref())?;
    Ok(ConfigurationExchangePreviewResponse {
        revision: preview.revision,
        restart_required: preview.restart_required,
        preserved: preview.preserved,
        has_telegram_bot_token: exchange.telegram_bot_token().is_some(),
    })
}

#[tauri::command]
pub(crate) fn cancel_configuration_exchange() -> Result<(), String> {
    if let Some(token) = CONFIGURATION_EXCHANGE_CANCELLATION
        .lock()
        .map_err(|_| "configuration exchange cancellation lock poisoned")?
        .as_ref()
    {
        token.cancel();
    }
    Ok(())
}

/// Releases the in-flight marker on every exit path, including a panic.
pub(super) struct ConfigurationExchangeWait;
impl Drop for ConfigurationExchangeWait {
    fn drop(&mut self) {
        if let Ok(mut token) = CONFIGURATION_EXCHANGE_CANCELLATION.lock() {
            *token = None;
        }
    }
}

pub(super) static CONFIGURATION_EXCHANGE_CANCELLATION: Mutex<Option<CancellationToken>> =
    Mutex::new(None);

/// How long a configuration apply may wait for running sessions to drain.
#[cfg(any(target_os = "linux", windows))]
pub(super) const CONFIGURATION_EXCHANGE_WAIT: std::time::Duration =
    std::time::Duration::from_secs(30);

/// Wait for exclusive workspace maintenance, classifying why it ended.
///
/// `WorkspaceGuard::drain` reports cancellation and genuine contention with the
/// same `LockError::Contended`, because the workflow layer must not know about
/// business cancellation. The mapping therefore happens here, where the token
/// and the deadline are both visible:
///
/// - a cancel observed by this wait is reported as `cancelled`, so the UI can
///   say "nothing was written" instead of showing a lock failure;
/// - a real I/O failure is never reported as cancellation;
/// - a genuine timeout is distinct from both.
///
/// The classification is a last observation, not a claim that no cancel can
/// arrive later. A cancel that lands after the drain succeeded is handled by the
/// commit-acceptance check inside `persist_preview`.
#[cfg(any(target_os = "linux", windows))]
pub(super) fn exchange_apply_wait(
    lock_dir: &std::path::Path,
    cancellation: &CancellationToken,
    timeout: std::time::Duration,
) -> Result<xarchive_workflow::maintenance::MaintenanceGuard, String> {
    let deadline = std::time::Instant::now() + timeout;
    match WorkspaceGuard::drain(lock_dir, || {
        cancellation.is_cancelled() || std::time::Instant::now() >= deadline
    }) {
        Ok(guard) => Ok(guard),
        Err(xarchive_workflow::coordination::LockError::Io) => {
            Err("workspace maintenance unavailable: cannot open the coordination lock".into())
        }
        Err(_) if cancellation.is_cancelled() => Err(
            "configuration exchange apply cancelled while waiting for workspace maintenance".into(),
        ),
        Err(_) if std::time::Instant::now() >= deadline => {
            Err("configuration exchange apply timed out waiting for workspace maintenance".into())
        }
        // `WorkspaceGuard::drain` only polls, so it cannot block on a holder
        // that never releases without either the deadline or the cancel firing.
        Err(error) => Err(format!("workspace maintenance unavailable: {error}")),
    }
}

/// Persist the preview under an already-held maintenance guard.
///
/// This is the write half of the apply transaction, separated from IPC plumbing
/// so the tests exercise the same code the command runs. The caller must hold the
/// `RuntimeState` lock, which is what makes the runtime swap and the durable
/// rename one acceptance point for this process.
#[cfg(any(target_os = "linux", windows))]
pub(super) fn exchange_apply_persist(
    exchange: &crate::config::ConfigurationExchange,
    expected_revision: &str,
    local: &mut crate::config::AppConfig,
    paths: &crate::portable::PortablePaths,
    maintenance: &xarchive_workflow::maintenance::MaintenanceGuard,
    cancellation: &CancellationToken,
) -> Result<crate::config::ConfigurationExchangePreview, String> {
    exchange.persist_preview(
        local,
        paths,
        expected_revision,
        maintenance,
        Some(cancellation),
    )
}

/// Apply a validated exchange under the workspace maintenance barrier.
///
/// The turnstile/active lock is what stops new production sessions
/// while existing ones drain, so config persistence cannot race a writer. The
/// wait is cancellable through `cancel_configuration_exchange`; a cancel observed
/// before the write's acceptance point leaves the durable and runtime
/// configuration untouched.
///
/// The boundary is **commit acceptance**, not the rename: `persist_preview`
/// re-reads the durable bytes, the expected revision and the cancellation token
/// immediately before it creates the temporary file. A cancel that lands after
/// that read is not rolled back — it reports the applied revision instead of a
/// cancelled result, which is the approved contract.
///
/// This is an `async` command on purpose. A synchronous `#[tauri::command]` is
/// executed inline on the IPC thread (`tauri` `Webview::on_message` ->
/// `run_invoke_handler` -> `body_blocking`), so a blocking drain wait would
/// occupy that thread and the cancel command could never run. The wait now
/// happens on a blocking worker instead.
#[tauri::command]
pub(crate) async fn apply_configuration_exchange(
    state: State<'_, Mutex<RuntimeState>>,
    document: String,
    expected_revision: String,
    import_secrets: Option<bool>,
) -> Result<ConfigurationExchangeApplyResponse, String> {
    #[cfg(not(any(target_os = "linux", windows)))]
    {
        let _ = (state, document, expected_revision);
        return Err("configuration exchange apply is not implemented on this platform".into());
    }
    #[cfg(any(target_os = "linux", windows))]
    {
        let exchange = crate::config::ConfigurationExchange::parse(&document)?;
        let cancellation = CancellationToken::new();
        {
            let mut active = CONFIGURATION_EXCHANGE_CANCELLATION
                .lock()
                .map_err(|_| "configuration exchange cancellation lock poisoned")?;
            if active.is_some() {
                return Err("another configuration exchange apply is active".into());
            }
            *active = Some(cancellation.clone());
        }
        let _wait = ConfigurationExchangeWait;
        let (portable_root, database_path) = {
            let state = state.lock().map_err(|_| "runtime state lock poisoned")?;
            (
                state.portable_root.clone(),
                state.executor.database_path().to_owned(),
            )
        };
        let paths = crate::portable::PortablePaths::from_root(portable_root);
        let lock_dir = database_path
            .parent()
            .ok_or("database path has no parent")?
            .join("locks");
        let wait_token = cancellation.clone();
        // Run the blocking drain on a worker so the IPC thread stays free to
        // deliver `cancel_configuration_exchange`.
        let maintenance = tauri::async_runtime::spawn_blocking(move || {
            exchange_apply_wait(&lock_dir, &wait_token, CONFIGURATION_EXCHANGE_WAIT)
        })
        .await
        .map_err(|error| format!("configuration exchange apply task failed: {error}"))??;
        let (preview, secret_import_plan) = {
            let mut state = state.lock().map_err(|_| "runtime state lock poisoned")?;
            let preview = exchange_apply_persist(
                &exchange,
                &expected_revision,
                &mut state.config,
                &paths,
                &maintenance,
                &cancellation,
            )?;
            let plan = if import_secrets.unwrap_or(false) {
                exchange.telegram_bot_token().map(|token| {
                    (
                        state.telegram_secrets.clone(),
                        state.executor.database_path().to_owned(),
                        state.config.telegram.clone(),
                        state.telegram_proxy().ok().flatten(),
                        token.to_owned(),
                    )
                })
            } else {
                None
            };
            (preview, plan)
        };
        drop(maintenance);

        let mut telegram_token_imported = false;
        let mut telegram_token_note = None;
        if let Some((Some(mut store), db_path, tg_config, proxy, raw_token)) = secret_import_plan {
            let res = tauri::async_runtime::spawn_blocking(move || {
                crate::commands::migration_secrets::activate_imported_telegram_bot_token(
                    &mut store, &db_path, &tg_config, proxy, &raw_token,
                )
            })
            .await
            .map_err(|e| format!("Bot Token 导入任务异常：{e}"))?;
            match res {
                Ok(_) => {
                    telegram_token_imported = true;
                    if let Ok(mut guard) = state.lock() {
                        let _ = guard.restart_telegram_sender();
                    }
                }
                Err(error) => {
                    telegram_token_note =
                        Some(format!("配置已应用，但 Bot Token 校验失败：{error}"));
                }
            }
        } else if secret_import_plan.is_some() {
            telegram_token_note =
                Some("配置已应用，但当前平台凭据库不可用，未能写入 Bot Token。".to_owned());
        }

        Ok(ConfigurationExchangeApplyResponse {
            revision: preview.revision,
            restart_required: preview.restart_required,
            preserved: preview.preserved,
            telegram_token_imported,
            telegram_token_note,
        })
    }
}
