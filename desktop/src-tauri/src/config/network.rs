use serde::{Deserialize, Serialize};

pub const MIN_NETWORK_TIMEOUT_SECONDS: u64 = 1;
pub const MAX_NETWORK_TIMEOUT_SECONDS: u64 = 86_400;
pub const MIN_ARIA2_MAX_TRIES: u32 = 1;
pub const MAX_ARIA2_MAX_TRIES: u32 = 100;

/// How the application routes outbound network traffic.
///
/// The three states and their meaning are owned by the shared layer, so the
/// Desktop configuration, the child-process rules, and the settings surface
/// cannot drift apart.
pub use xarchive_core::ProxyMode;

/// Network configuration shared by extraction, aria2 transfer and Telegram.
///
/// One section feeds every network boundary so a deployment behind a proxy is
/// configured once and diagnosed in one place. `proxy` may carry credentials:
/// it is handed to child processes (through the environment where the tool
/// supports it) and is only ever exposed through [`NetworkConfig::redacted_proxy`]
/// and [`NetworkConfig::diagnostics`].
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct NetworkConfig {
    /// The routing mode.
    ///
    /// A configuration written before this field existed deserializes as
    /// `System`, which is what the application did at the time. `load` then
    /// consults [`NetworkConfig::proxy_mode_declared`] to tell that case apart
    /// from a document that deliberately states `system`, because the two must
    /// not be migrated the same way.
    #[serde(default)]
    pub proxy_mode: ProxyMode,
    /// Whether the loaded document actually carried a `proxy_mode` key.
    ///
    /// This is derived from the raw document at load time and is never written
    /// back, so a save always records the current mode explicitly.
    #[serde(skip)]
    pub proxy_mode_declared: bool,
    /// The manual proxy value. Only meaningful for [`ProxyMode::Manual`].
    #[serde(default)]
    pub proxy: Option<String>,
    #[serde(default = "default_extraction_timeout_seconds")]
    pub extraction_timeout_seconds: u64,
    #[serde(default = "default_discovery_timeout_seconds")]
    pub discovery_timeout_seconds: u64,
    #[serde(default = "default_aria2_connect_timeout_seconds")]
    pub aria2_connect_timeout_seconds: u64,
    #[serde(default = "default_aria2_idle_timeout_seconds")]
    pub aria2_idle_timeout_seconds: u64,
    #[serde(default = "default_aria2_max_tries")]
    pub aria2_max_tries: u32,
    #[serde(default = "default_transfer_timeout_seconds")]
    pub transfer_timeout_seconds: u64,
    #[serde(default = "default_telegram_timeout_seconds")]
    pub telegram_timeout_seconds: u64,
}

pub(super) fn default_extraction_timeout_seconds() -> u64 {
    300
}
fn default_discovery_timeout_seconds() -> u64 {
    600
}
fn default_aria2_connect_timeout_seconds() -> u64 {
    30
}
fn default_aria2_idle_timeout_seconds() -> u64 {
    60
}
fn default_aria2_max_tries() -> u32 {
    3
}
fn default_transfer_timeout_seconds() -> u64 {
    1800
}
fn default_telegram_timeout_seconds() -> u64 {
    30
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            proxy_mode: ProxyMode::System,
            // A default-constructed value was never read from a document, so it
            // carries no legacy claim.
            proxy_mode_declared: false,
            proxy: None,
            extraction_timeout_seconds: default_extraction_timeout_seconds(),
            discovery_timeout_seconds: default_discovery_timeout_seconds(),
            aria2_connect_timeout_seconds: default_aria2_connect_timeout_seconds(),
            aria2_idle_timeout_seconds: default_aria2_idle_timeout_seconds(),
            aria2_max_tries: default_aria2_max_tries(),
            transfer_timeout_seconds: default_transfer_timeout_seconds(),
            telegram_timeout_seconds: default_telegram_timeout_seconds(),
        }
    }
}

/// Redacted network view exposed to the settings UI and diagnostics.
#[allow(dead_code)] // Reserved for the platform settings/diagnostic surface.
#[derive(Clone, Debug, Serialize)]
pub struct NetworkDiagnostics {
    pub proxy_mode: String,
    pub proxy: Option<String>,
    pub proxy_configured: bool,
    /// The manual value in use. A configured value that the current mode
    /// ignores is reported as not configured, so the UI cannot imply that a
    /// stored value is in effect.
    pub proxy_active: bool,
    pub extraction_timeout_seconds: u64,
    pub discovery_timeout_seconds: u64,
    pub aria2_connect_timeout_seconds: u64,
    pub aria2_idle_timeout_seconds: u64,
    pub aria2_max_tries: u32,
    pub transfer_timeout_seconds: u64,
    pub telegram_timeout_seconds: u64,
}

impl NetworkConfig {
    /// Reconcile a freshly loaded configuration with the proxy mode rules.
    ///
    /// A configuration written before the mode existed carried only `proxy`. A
    /// non-empty value therefore means the user had configured a proxy by hand,
    /// so it loads as `Manual` rather than silently becoming `System` and
    /// changing the route. An empty value loads as `System`, which reproduces
    /// the previous inherit-the-environment behavior.
    ///
    /// A document that states its mode is never rewritten: a user who selected
    /// `system` while a value was still stored must keep that choice.
    pub fn apply_legacy_migration(&mut self) {
        if self.proxy_mode_declared {
            return;
        }
        if self.normalized_proxy().is_some() {
            self.proxy_mode = ProxyMode::Manual;
        }
    }

    /// The configured proxy with surrounding whitespace removed.
    pub fn normalized_proxy(&self) -> Option<String> {
        self.proxy
            .as_deref()
            .map(str::trim)
            .filter(|proxy| !proxy.is_empty())
            .map(str::to_owned)
    }

    /// The manual proxy, but only when `Manual` is the active mode.
    ///
    /// A stored value under `System` or `Direct` is not in effect and must not
    /// be handed to any client or child process.
    pub fn active_manual_proxy(&self) -> Option<String> {
        match self.proxy_mode {
            ProxyMode::Manual => self.normalized_proxy(),
            ProxyMode::System | ProxyMode::Direct => None,
        }
    }

    /// The configured proxy in a form that is safe to display or log.
    #[allow(dead_code)] // Consumed by the platform settings/diagnostic surface.
    pub fn redacted_proxy(&self) -> Option<String> {
        self.active_manual_proxy()
            .map(|proxy| xarchive_core::redact_url_credentials(&proxy))
    }

    /// Literal secrets that must never reach SQLite, logs or browser messages.
    pub fn secrets(&self) -> Vec<String> {
        self.normalized_proxy().into_iter().collect()
    }

    /// Environment handed to the Sidecar worker process.
    ///
    /// The proxy travels as an environment variable rather than a command-line
    /// argument, so credentials stay out of process listings and command echoes.
    /// The mode travels with it so the Sidecar can suppress the variables it
    /// inherits when the mode is `Direct`.
    pub fn sidecar_env(&self) -> Vec<(String, String)> {
        let mut environment = vec![(
            "XARCHIVE_PROXY_MODE".to_owned(),
            self.proxy_mode.as_str().to_owned(),
        )];
        environment.extend(
            xarchive_core::ChildEnvironment::for_mode(self.proxy_mode, self.normalized_proxy()).set,
        );
        environment
    }

    /// The variables the Sidecar process must drop so the mode is honored.
    ///
    /// `Direct` has to actively remove inherited variables; setting an empty
    /// value is not equivalent, because a child that sees an empty string may
    /// still treat it as configured.
    pub fn sidecar_env_remove(&self) -> Vec<String> {
        xarchive_core::ChildEnvironment::for_mode(self.proxy_mode, self.normalized_proxy()).remove
    }

    /// Sidecar arguments for the unified timeouts (non-secret values only).
    pub fn sidecar_args(&self) -> Vec<String> {
        vec![
            "--timeout-seconds".to_owned(),
            self.extraction_timeout_seconds.to_string(),
            "--discovery-timeout-seconds".to_owned(),
            self.discovery_timeout_seconds.to_string(),
        ]
    }

    #[allow(dead_code)] // Consumed by the platform settings/diagnostic surface.
    pub fn diagnostics(&self) -> NetworkDiagnostics {
        NetworkDiagnostics {
            proxy_mode: self.proxy_mode.as_str().to_owned(),
            proxy: self.redacted_proxy(),
            proxy_configured: self.normalized_proxy().is_some(),
            proxy_active: self.active_manual_proxy().is_some(),
            extraction_timeout_seconds: self.extraction_timeout_seconds,
            discovery_timeout_seconds: self.discovery_timeout_seconds,
            aria2_connect_timeout_seconds: self.aria2_connect_timeout_seconds,
            aria2_idle_timeout_seconds: self.aria2_idle_timeout_seconds,
            aria2_max_tries: self.aria2_max_tries,
            transfer_timeout_seconds: self.transfer_timeout_seconds,
            telegram_timeout_seconds: self.telegram_timeout_seconds,
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        for (field, value) in [
            (
                "extraction_timeout_seconds",
                self.extraction_timeout_seconds,
            ),
            ("discovery_timeout_seconds", self.discovery_timeout_seconds),
            (
                "aria2_connect_timeout_seconds",
                self.aria2_connect_timeout_seconds,
            ),
            (
                "aria2_idle_timeout_seconds",
                self.aria2_idle_timeout_seconds,
            ),
            ("transfer_timeout_seconds", self.transfer_timeout_seconds),
            ("telegram_timeout_seconds", self.telegram_timeout_seconds),
        ] {
            if !(MIN_NETWORK_TIMEOUT_SECONDS..=MAX_NETWORK_TIMEOUT_SECONDS).contains(&value) {
                return Err(format!(
                    "network.{field} must be between {MIN_NETWORK_TIMEOUT_SECONDS} and {MAX_NETWORK_TIMEOUT_SECONDS} seconds"
                ));
            }
        }
        if !(MIN_ARIA2_MAX_TRIES..=MAX_ARIA2_MAX_TRIES).contains(&self.aria2_max_tries) {
            return Err(format!(
                "network.aria2_max_tries must be between {MIN_ARIA2_MAX_TRIES} and {MAX_ARIA2_MAX_TRIES}"
            ));
        }
        if let Some(proxy) = self.active_manual_proxy() {
            validate_proxy(&proxy)?;
        }
        if self.proxy_mode == ProxyMode::Manual && self.normalized_proxy().is_none() {
            return Err("network.proxy is required when proxy_mode is manual".to_owned());
        }
        Ok(())
    }
}

/// Reject proxy values that cannot be handed to a child process safely.
fn validate_proxy(proxy: &str) -> Result<(), String> {
    if proxy
        .chars()
        .any(|character| character.is_whitespace() || character.is_control())
    {
        return Err("network.proxy must not contain whitespace or control characters".to_owned());
    }
    let rest = match proxy.split_once("://") {
        Some((scheme, rest)) => {
            let scheme = scheme.to_ascii_lowercase();
            if !matches!(
                scheme.as_str(),
                "http" | "https" | "socks4" | "socks5" | "socks5h" | "ftp"
            ) {
                return Err(format!("network.proxy scheme '{scheme}' is not supported"));
            }
            rest
        }
        None => proxy,
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = authority.rsplit('@').next().unwrap_or_default();
    if host.trim().is_empty() {
        return Err("network.proxy must include a host".to_owned());
    }
    Ok(())
}
