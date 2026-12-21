use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::State;
use xarchive_core::ProxyDecision;

use crate::RuntimeState;
use crate::config::ProxyMode;
use crate::proxy::ProxyHttpClient;

use super::executor_config_for;

/// The proxy settings the Settings page reads and writes.
///
/// The stored value is never returned. `proxy` comes back empty unless the user
/// is editing it, so the frontend can never read back a stored credential.
#[derive(Debug, Serialize, ts_rs::TS)]
pub struct NetworkSettings {
    pub proxy_mode: String,
    /// Empty when nothing is stored, or when a value is stored but not in
    /// effect. The UI shows the redacted summary from `proxy_summary`.
    pub proxy: String,
    pub proxy_summary: Option<String>,
    pub proxy_configured: bool,
    pub proxy_active: bool,
    pub supported_modes: Vec<String>,
    pub system_proxy_note: String,
    pub system_proxy_supported: bool,
}

#[derive(Debug, Clone, Deserialize, ts_rs::TS)]
pub struct NetworkSettingsInput {
    pub proxy_mode: String,
    #[serde(default)]
    pub proxy: Option<String>,
}

#[derive(Debug, Serialize, ts_rs::TS)]
pub struct ProxyDiagnostic {
    pub mode: String,
    pub url: String,
    /// `proxy`, `direct`, `failed`, or `unsupported`.
    pub route: String,
    /// The redacted proxy. Never contains credentials.
    pub proxy: Option<String>,
    pub message: String,
    /// Which layer produced the route: `environment`, `system-static`, `pac`,
    /// `wpad`, `manual`, or `explicit-direct`.
    pub source: String,
    /// Every candidate in priority order, redacted. A PAC result such as
    /// `PROXY a; DIRECT` produces more than one entry.
    pub candidates: Vec<String>,
    /// The redacted system configuration behind `System` mode.
    pub system: ProxySystemSummary,
}

/// The display-safe system proxy configuration.
#[derive(Debug, serde::Serialize, ts_rs::TS)]
pub struct ProxySystemSummary {
    /// Which resolver backs `System` mode.
    pub backend: String,
    /// Whether an environment proxy is set for this process.
    pub environment_proxy: bool,
    /// The effective `no_proxy` entries.
    pub bypass: Vec<String>,
    /// Whether the OS asked for automatic discovery.
    pub auto_detect: bool,
    /// The redacted PAC URL, when one is configured.
    pub pac_url: Option<String>,
    /// PAC/WPAD source state.
    pub pac_state: Option<String>,
    /// Redacted static system proxy entries.
    pub static_proxies: Vec<String>,
    /// The OS proxy bypass list.
    pub system_bypass: Option<String>,
    /// The resolver configuration revision; a change invalidates cached routes.
    #[ts(type = "number")]
    pub generation: u64,
    /// Whether a child process (gallery-dl, aria2) can follow the current
    /// policy on its own, or the caller must route each request itself.
    pub child_coverage: String,
}

fn network_settings(state: &RuntimeState) -> NetworkSettings {
    let diagnostics = state.config.network.diagnostics();
    NetworkSettings {
        proxy_mode: diagnostics.proxy_mode,
        proxy: String::new(),
        proxy_summary: diagnostics.proxy,
        proxy_configured: diagnostics.proxy_configured,
        proxy_active: diagnostics.proxy_active,
        supported_modes: vec![
            ProxyMode::System.as_str().to_owned(),
            ProxyMode::Direct.as_str().to_owned(),
            ProxyMode::Manual.as_str().to_owned(),
        ],
        system_proxy_note: system_proxy_note(),
        system_proxy_supported: system_proxy_supported(),
    }
}

/// What `System` actually resolves to on this platform.
///
/// The Settings page shows this rather than promising platform-wide system proxy
/// support, because the resolver only reads the process environment until the
/// Windows native resolver lands.
pub(super) fn system_proxy_note() -> String {
    if cfg!(target_os = "windows") {
        "System follows the Windows static proxy, bypass list, PAC and WPAD the way the \
         operating system does, resolving each URL against the current policy. A PAC or \
         WPAD policy is not handed to gallery-dl or aria2, because those read the proxy \
         environment only once and cannot route per URL; such a job is refused instead \
         of running without the policy."
            .to_owned()
    } else {
        "System follows the proxy environment variables of the launching process.".to_owned()
    }
}

/// Whether this platform can resolve a system proxy beyond the environment.
///
/// Windows resolves through the native OS resolver, including per-URL PAC and
/// WPAD. Other platforms read the launching process's environment, which has no
/// equivalent, so they report false and the page does not overstate it.
pub(super) fn system_proxy_supported() -> bool {
    cfg!(target_os = "windows")
}

/// Push a saved network configuration into the running runtime.
///
/// The executor holds a copy of the configuration, so a mode change only takes
/// effect once this runs. Reusing `replace_executor` keeps the Browser transport
/// on the same service generation instead of pointing it at a closed executor.
fn apply_network_config(state: &mut RuntimeState) -> Result<(), String> {
    let config = executor_config_for(state, &state.config);
    state.replace_executor(config)
}

/// The display name for a child-process coverage answer.
fn child_coverage_name(coverage: crate::proxy::ChildProxyCoverage) -> String {
    match coverage {
        crate::proxy::ChildProxyCoverage::InheritsEnvironment => "inherits-environment".to_owned(),
        crate::proxy::ChildProxyCoverage::RequiresCallerRouting => {
            "requires-caller-routing".to_owned()
        }
        crate::proxy::ChildProxyCoverage::NotApplicable => "not-applicable".to_owned(),
    }
}

pub(super) fn route_name(decision: &ProxyDecision) -> &'static str {
    match decision {
        ProxyDecision::Direct => "direct",
        ProxyDecision::Proxy(_) => "proxy",
        ProxyDecision::ResolutionFailed(_) => "failed",
        ProxyDecision::Unsupported(_) => "unsupported",
    }
}

pub(super) fn route_message(decision: &ProxyDecision) -> String {
    match decision {
        ProxyDecision::Direct => "This destination connects without a proxy.".to_owned(),
        ProxyDecision::Proxy(_) => {
            "This destination connects through the resolved proxy.".to_owned()
        }
        ProxyDecision::ResolutionFailed(reason) => {
            format!("The system proxy could not be resolved: {reason}. No request was sent.")
        }
        ProxyDecision::Unsupported(reason) => {
            format!("The selected mode cannot be applied: {reason}")
        }
    }
}

#[tauri::command]
pub(crate) fn get_network_settings(
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<NetworkSettings, String> {
    let state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    Ok(network_settings(&state))
}

#[tauri::command]
pub(crate) fn save_network_settings(
    state: State<'_, Mutex<RuntimeState>>,
    settings: NetworkSettingsInput,
) -> Result<NetworkSettings, String> {
    let mode = ProxyMode::parse(&settings.proxy_mode)?;
    let mut state = state
        .lock()
        .map_err(|_| "runtime state lock poisoned".to_owned())?;
    let requested = settings
        .proxy
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    match mode {
        // Switching away from `Manual` keeps the stored value, so returning to
        // `Manual` later does not require the user to retype a credential.
        ProxyMode::Manual => {
            let value = requested
                .or_else(|| state.config.network.normalized_proxy())
                .ok_or_else(|| "a proxy address is required when the mode is manual".to_owned())?;
            state.config.network.proxy = Some(value);
        }
        _ => {
            if let Some(value) = requested {
                state.config.network.proxy = Some(value);
            }
        }
    }
    state.config.network.proxy_mode = mode;
    // The mode is now explicit, so a later load must not re-run the migration.
    state.config.network.proxy_mode_declared = true;
    let paths = crate::portable::PortablePaths::from_root(state.portable_root.clone());
    // Only the redacted summary may be logged: the configured value itself can
    // carry credentials and must never reach the log file.
    state.debug(
        "network",
        &format!(
            "applying mode={} summary={:?}",
            state.config.network.proxy_mode.as_str(),
            state.config.network.diagnostics(),
        ),
    );
    state.config.save(&paths)?;
    // A saved mode that the runtime then refuses to apply must not be reported
    // as success, so this failure surfaces instead of leaving the old route
    // active behind a "saved" message.
    apply_network_config(&mut state)?;
    // The redaction list now has to cover the proxy that was just stored, so the
    // log file is rebuilt the same way the logging settings command rebuilds it.
    state.log_file = crate::logging::LogFile::open(
        &state.logs_root,
        state.config.logging.effective_level(),
        state.config.logging.max_files,
    )
    .map(|log| log.with_secrets(state.config.log_secrets()))
    .ok();
    Ok(network_settings(&state))
}

/// Resolve the route for one URL without sending a request.
///
/// This is a diagnostic, not a connectivity test: it reports what the resolver
/// decided, so the Settings page can show a real result rather than a claim.
/// Resolution runs on a worker thread because a Windows PAC or WPAD lookup can
/// block, and the UI thread must stay responsive.
#[tauri::command]
pub(crate) fn inspect_proxy_route(
    state: State<'_, Mutex<RuntimeState>>,
    url: String,
) -> Result<ProxyDiagnostic, String> {
    let target = url.trim().to_owned();
    if target.is_empty() {
        return Err("a URL is required".to_owned());
    }
    let client = {
        let state = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        ProxyHttpClient::from_config(&state.config.network)
    };
    let resolved_url = target.clone();
    let mode = client.mode();
    // Resolution is moved off the calling thread because a platform resolver may
    // block. The UI thread must never wait on a PAC or WPAD lookup.
    let coverage_url = target.clone();
    let (resolution, system, child_coverage) = std::thread::spawn(move || {
        (
            client.resolution_for(&resolved_url),
            client.describe_system(),
            child_coverage_name(client.child_proxy_coverage(&coverage_url)),
        )
    })
    .join()
    .map_err(|_| "proxy resolution thread panicked".to_owned())?;

    let decision = resolution.to_decision();
    Ok(ProxyDiagnostic {
        mode: mode.as_str().to_owned(),
        url: target,
        route: route_name(&decision).to_owned(),
        proxy: decision.redacted_proxy(),
        message: route_message(&decision),
        source: resolution.source.as_str().to_owned(),
        candidates: resolution.redacted_candidates(),
        system: ProxySystemSummary {
            backend: system.backend,
            environment_proxy: system.environment_proxy,
            bypass: system.bypass,
            auto_detect: system.auto_detect,
            pac_url: system.pac_url,
            pac_state: system.pac_state,
            static_proxies: system.static_proxies,
            system_bypass: system.system_bypass,
            generation: system.generation,
            child_coverage,
        },
    })
}

/// Report the system proxy configuration without resolving any URL.
///
/// Reading the OS configuration may evaluate a PAC script, so this runs off
/// the calling thread for the same reason as [`inspect_proxy_route`].
#[tauri::command]
pub(crate) fn get_system_proxy_status(
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<ProxySystemSummary, String> {
    let client = {
        let state = state
            .lock()
            .map_err(|_| "runtime state lock poisoned".to_owned())?;
        ProxyHttpClient::from_config(&state.config.network)
    };
    let probe = crate::proxy::SIDECAR_PROXY_PROBE_URL.to_owned();
    let (system, child_coverage) = std::thread::spawn(move || {
        (
            client.describe_system(),
            child_coverage_name(client.child_proxy_coverage(&probe)),
        )
    })
    .join()
    .map_err(|_| "proxy status thread panicked".to_owned())?;
    Ok(ProxySystemSummary {
        backend: system.backend,
        environment_proxy: system.environment_proxy,
        bypass: system.bypass,
        auto_detect: system.auto_detect,
        pac_url: system.pac_url,
        pac_state: system.pac_state,
        static_proxies: system.static_proxies,
        system_bypass: system.system_bypass,
        generation: system.generation,
        child_coverage,
    })
}
