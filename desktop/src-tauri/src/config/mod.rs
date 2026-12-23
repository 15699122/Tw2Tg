use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use crate::portable::{PortablePaths, resolve_config_path};

mod exchange;
mod network;
mod policies;
mod telegram;
mod watch;

#[allow(unused_imports)]
pub(crate) use exchange::{
    ConfigurationExchange, ConfigurationExchangePreview, ConfigurationExchangeSettings,
};
#[allow(unused_imports)]
pub use network::{
    MAX_ARIA2_MAX_TRIES, MAX_NETWORK_TIMEOUT_SECONDS, MIN_ARIA2_MAX_TRIES,
    MIN_NETWORK_TIMEOUT_SECONDS, NetworkConfig, NetworkDiagnostics, ProxyMode,
};
#[allow(unused_imports)]
pub use policies::{
    AutoRetryConfig, MAX_AUTO_RETRY_DELAY_SECONDS, MAX_AUTO_RETRY_MAX_ATTEMPTS,
    MAX_CUSTOM_SOUND_BYTES, MIN_AUTO_RETRY_DELAY_SECONDS, MIN_AUTO_RETRY_MAX_ATTEMPTS,
    NotificationConfig,
};
#[allow(unused_imports)]
pub use telegram::{
    CredentialRotationResumePolicy, TELEGRAM_BOT_TOKEN_KEY, TelegramConfig, TelegramSettings,
    VerifiedTelegramCapability, telegram_max_upload_bytes,
};
#[allow(unused_imports)]
pub use watch::{
    DEFAULT_WATCH_BACKOFF_BASE_MINUTES, DEFAULT_WATCH_INTERVAL_MINUTES,
    DEFAULT_WATCH_JITTER_RATIO_PERCENT, DEFAULT_WATCH_LOOKBACK_BUFFER_MINUTES,
    DEFAULT_WATCH_MAX_CONSECUTIVE_FAILURES, DEFAULT_WATCH_MAX_TWEETS_PER_RUN,
    DEFAULT_WATCH_STARTUP_DELAY_SECONDS, MAX_WATCH_BACKOFF_BASE_MINUTES,
    MAX_WATCH_INTERVAL_MINUTES, MAX_WATCH_JITTER_RATIO_PERCENT, MAX_WATCH_LOOKBACK_BUFFER_MINUTES,
    MAX_WATCH_MAX_CONSECUTIVE_FAILURES, MAX_WATCH_MAX_TWEETS_PER_RUN,
    MAX_WATCH_STARTUP_DELAY_SECONDS, MIN_WATCH_BACKOFF_BASE_MINUTES, MIN_WATCH_INTERVAL_MINUTES,
    MIN_WATCH_MAX_CONSECUTIVE_FAILURES, MIN_WATCH_MAX_TWEETS_PER_RUN,
    MIN_WATCH_STARTUP_DELAY_SECONDS, WatchConfig,
};

pub const DEFAULT_LOG_MAX_FILES: usize = 5;
pub const MIN_LOG_MAX_FILES: usize = 1;
pub const MAX_LOG_MAX_FILES: usize = 100;

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, ts_rs::TS)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Error,
    Warning,
    #[default]
    Info,
    Debug,
    Silent,
}

impl LogLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Info => "info",
            Self::Debug => "debug",
            Self::Silent => "silent",
        }
    }
}

/// Logging behavior for the application.
///
/// `level` is optional on purpose. `None` means "follow the build channel",
/// so a fresh pre-release installation defaults to `debug` while a fresh
/// stable release defaults to `info`. `Some(..)` is an explicit user choice and
/// always wins over the channel default, which is what keeps an existing
/// installation's stored level from being silently rewritten on upgrade.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct LoggingConfig {
    #[serde(default = "default_logs_directory")]
    pub directory: String,
    #[serde(default)]
    pub level: Option<LogLevel>,
    #[serde(default = "default_max_files")]
    pub max_files: usize,
}

impl LoggingConfig {
    /// The level the application actually applies.
    ///
    /// This is the only value the runtime, the status command, and the log
    /// page should read; reading `level` directly would confuse "not chosen"
    /// with "chosen as the default".
    pub fn effective_level(&self) -> LogLevel {
        self.level
            .unwrap_or_else(crate::build_channel::channel_default_log_level)
    }
}

fn default_logs_directory() -> String {
    "./logs".to_owned()
}
fn default_max_files() -> usize {
    DEFAULT_LOG_MAX_FILES
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct StorageConfig {
    #[serde(default = "default_database_path")]
    pub database: String,
    #[serde(default = "default_cache_path")]
    pub cache: String,
}

fn default_database_path() -> String {
    "./config/archive.sqlite3".to_owned()
}
fn default_cache_path() -> String {
    "./cache".to_owned()
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DownloadConfig {
    #[serde(default = "default_download_mode")]
    pub mode: String,
    #[serde(default = "default_download_path")]
    pub directory: String,
    #[serde(default)]
    pub initialized: bool,
    /// Whether the desktop uses the converged aria2 transfer pipeline.
    ///
    /// Production runtime is converged to `aria2-only` (`gallery-dl` extraction
    /// followed by `aria2` transfer). The field remains deserializable so legacy
    /// configuration files containing `use_aria2: false` continue to load.
    #[serde(default = "default_use_aria2")]
    pub use_aria2: bool,
}

fn default_use_aria2() -> bool {
    true
}

fn default_download_mode() -> String {
    "portable".to_owned()
}
fn default_download_path() -> String {
    "./download".to_owned()
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SidecarConfig {
    #[serde(default = "default_sidecar_worker_path")]
    pub worker: String,
    #[serde(default = "default_gallery_dl_path")]
    pub gallery_dl: String,
    #[serde(default = "default_aria2_path")]
    pub aria2: String,
}

fn default_sidecar_worker_path() -> String {
    "./sidecar/xarchive-downloader/xarchive-downloader.exe".to_owned()
}

fn default_gallery_dl_path() -> String {
    "./sidecar/gallery-dl/gallery-dl.exe".to_owned()
}
fn default_aria2_path() -> String {
    "./sidecar/aria2/aria2c.exe".to_owned()
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ExtensionConfig {
    #[serde(default = "default_extension_path")]
    pub directory: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub sha256: Option<String>,
}

fn default_extension_path() -> String {
    "./extension".to_owned()
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct UpdateConfig {
    #[serde(default)]
    pub channel: Option<crate::updater::UpdateChannel>,
}

impl UpdateConfig {
    pub fn effective_channel(&self) -> crate::updater::UpdateChannel {
        self.channel
            .unwrap_or_else(crate::updater::UpdateChannel::default_for_build)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AppConfig {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    #[serde(default)]
    pub storage: StorageConfig,
    #[serde(default)]
    pub download: DownloadConfig,
    #[serde(default)]
    pub logging: LoggingConfig,
    #[serde(default)]
    pub sidecar: SidecarConfig,
    #[serde(default)]
    pub network: NetworkConfig,
    #[serde(default)]
    pub extension: ExtensionConfig,
    /// Absent in documents written before Telegram configuration existed; it
    /// then loads as disabled rather than failing (plan TG-01).
    #[serde(default)]
    pub telegram: TelegramConfig,
    #[serde(default)]
    pub auto_retry: AutoRetryConfig,
    #[serde(default)]
    pub notification: NotificationConfig,
    #[serde(default)]
    pub reconcile_watch: crate::reconcile_watcher::ReconcileWatchConfig,
    #[serde(default)]
    pub watch: WatchConfig,
    #[serde(default)]
    pub update: UpdateConfig,
}

fn default_schema_version() -> u32 {
    1
}

impl Default for StorageConfig {
    fn default() -> Self {
        Self {
            database: default_database_path(),
            cache: default_cache_path(),
        }
    }
}
impl Default for DownloadConfig {
    fn default() -> Self {
        Self {
            mode: default_download_mode(),
            directory: default_download_path(),
            initialized: false,
            use_aria2: true,
        }
    }
}
impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            directory: default_logs_directory(),
            // No level here: the channel decides until the user picks one.
            level: None,
            max_files: DEFAULT_LOG_MAX_FILES,
        }
    }
}
impl Default for SidecarConfig {
    fn default() -> Self {
        Self {
            worker: default_sidecar_worker_path(),
            gallery_dl: default_gallery_dl_path(),
            aria2: default_aria2_path(),
        }
    }
}
impl Default for ExtensionConfig {
    fn default() -> Self {
        Self {
            directory: default_extension_path(),
            source: "bundled".to_owned(),
            version: None,
            sha256: None,
        }
    }
}
impl Default for AppConfig {
    fn default() -> Self {
        Self {
            schema_version: 1,
            storage: StorageConfig::default(),
            download: DownloadConfig::default(),
            logging: LoggingConfig::default(),
            sidecar: SidecarConfig::default(),
            network: NetworkConfig::default(),
            extension: ExtensionConfig::default(),
            telegram: TelegramConfig::default(),
            auto_retry: AutoRetryConfig::default(),
            notification: NotificationConfig::default(),
            reconcile_watch: crate::reconcile_watcher::ReconcileWatchConfig::default(),
            watch: WatchConfig::default(),
            update: UpdateConfig::default(),
        }
    }
}

/// Whether a raw configuration document states a proxy mode explicitly.
///
/// The distinction matters for migration: a document that never mentions the
/// mode predates the field and may carry a legacy proxy value, while a document
/// that states `system` made a deliberate choice that must be preserved.
///
/// A document that cannot be inspected returns `None` so the caller keeps the
/// deserialized value instead of guessing.
fn declares_proxy_mode(raw: &str) -> Option<bool> {
    let document = serde_yaml::from_str::<serde_yaml::Value>(raw).ok()?;
    let Some(network) = document.get("network") else {
        return Some(false);
    };
    Some(network.get("proxy_mode").is_some())
}

impl AppConfig {
    pub fn validate(&mut self) -> Result<(), String> {
        if !(MIN_LOG_MAX_FILES..=MAX_LOG_MAX_FILES).contains(&self.logging.max_files) {
            return Err(format!(
                "logging.max_files must be between {MIN_LOG_MAX_FILES} and {MAX_LOG_MAX_FILES}"
            ));
        }
        if self.schema_version != 1 {
            return Err(format!(
                "unsupported config schema_version {}",
                self.schema_version
            ));
        }
        self.network.validate()?;
        self.telegram.validate()?;
        self.auto_retry.validate()?;
        self.notification.validate()?;
        self.reconcile_watch.validate()?;
        self.watch.validate()?;
        Ok(())
    }

    /// Literal secrets that must never be written to SQLite, logs or browser
    /// messages (P2-A). Kept in one place so every sink redacts the same values.
    pub fn log_secrets(&self) -> Vec<String> {
        self.network.secrets()
    }

    pub fn database_path(&self, paths: &PortablePaths) -> PathBuf {
        resolve_config_path(&paths.root, &self.storage.database)
    }
    pub fn cache_path(&self, paths: &PortablePaths) -> PathBuf {
        resolve_config_path(&paths.root, &self.storage.cache)
    }
    pub fn download_path(&self, paths: &PortablePaths) -> PathBuf {
        paths.resolve_download_directory(Some(&self.download.directory))
    }
    pub fn logs_path(&self, paths: &PortablePaths) -> PathBuf {
        resolve_config_path(&paths.root, &self.logging.directory)
    }

    pub fn load(paths: &PortablePaths) -> (Self, Option<String>) {
        let Ok(raw) = fs::read_to_string(&paths.config_file) else {
            return (Self::default(), None);
        };
        match serde_yaml::from_str::<Self>(&raw) {
            // The migration runs before validation: a configuration written
            // before the mode existed carries a proxy but no mode, and it must
            // become a valid `Manual` rather than fail as an empty `Manual`.
            Ok(mut config) => {
                config.network.proxy_mode_declared =
                    declares_proxy_mode(&raw).unwrap_or(config.network.proxy_mode_declared);
                config.network.apply_legacy_migration();
                match config.validate() {
                    Ok(()) => (config, None),
                    Err(error) => (Self::default(), Some(error)),
                }
            }
            Err(error) => (
                Self::default(),
                Some(format!("invalid config.yaml: {error}")),
            ),
        }
    }

    pub fn save(&mut self, paths: &PortablePaths) -> Result<(), String> {
        self.validate()?;
        fs::create_dir_all(&paths.config_dir).map_err(|error| error.to_string())?;
        let content = serde_yaml::to_string(self).map_err(|error| error.to_string())?;
        let temporary = paths.config_file.with_extension("yaml.tmp");
        fs::write(&temporary, content).map_err(|error| error.to_string())?;
        fs::rename(&temporary, &paths.config_file).map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::network::default_extraction_timeout_seconds;
    use super::*;
    use crate::portable::PortablePaths;
    use xarchive_telegram::{EndpointMode, SecretStore};

    mod exchange;
    mod logging;
    mod network_proxy;
    mod paths;
    mod telegram;

    /// Load a full document the way [`AppConfig::load`] does, so the migration
    /// sees the same `proxy_mode_declared` signal a real load derives from the
    /// raw document rather than from the deserialized value.
    fn load_document(raw: &str) -> AppConfig {
        let paths = crate::portable::PortablePaths::from_root(std::env::temp_dir().join(format!(
            "xarchive-config-doc-{}-{}",
            std::process::id(),
            raw.len()
        )));
        let _ = std::fs::remove_dir_all(&paths.config_dir);
        fs::create_dir_all(&paths.config_dir).expect("config dir");
        fs::write(&paths.config_file, raw).expect("write config");
        let (config, error) = AppConfig::load(&paths);
        let _ = std::fs::remove_dir_all(&paths.config_dir);
        assert_eq!(error, None, "the document must load cleanly");
        config
    }

    #[test]
    fn watch_config_defaults_are_backward_compatible() {
        let config = load_document("schema_version: 1\n");
        assert_eq!(config.watch, WatchConfig::default());
        assert!(!config.watch.enabled);
    }

    #[test]
    fn notification_config_defaults_are_backward_compatible() {
        let config = load_document("schema_version: 1\n");
        assert_eq!(config.notification, NotificationConfig::default());
        assert!(!config.notification.sound_enabled);
        assert_eq!(config.notification.sound_source, "builtin");
        assert_eq!(config.notification.custom_sound_path, None);
        assert_eq!(config.notification.sound_volume, 70);
        assert!(config.notification.desktop_toast_enabled);
        assert!(config.notification.notify_on_complete);
        assert!(config.notification.notify_on_attention);
        assert!(config.notification.suppress_when_focused);
    }

    #[test]
    fn notification_config_validates_source_volume_and_extension() {
        let mut cfg = NotificationConfig {
            sound_source: "custom".to_owned(),
            custom_sound_path: Some("  C:/sounds/chime.MP3  ".to_owned()),
            sound_volume: 85,
            ..NotificationConfig::default()
        };
        assert!(cfg.validate().is_ok());
        assert_eq!(
            cfg.custom_sound_path.as_deref(),
            Some("C:/sounds/chime.MP3")
        );

        let mut bad_source = NotificationConfig {
            sound_source: "midi".to_owned(),
            ..NotificationConfig::default()
        };
        assert!(bad_source.validate().is_err());

        let mut bad_volume = NotificationConfig {
            sound_volume: 101,
            ..NotificationConfig::default()
        };
        assert!(bad_volume.validate().is_err());

        let mut bad_ext = NotificationConfig {
            custom_sound_path: Some("C:/sounds/alert.exe".to_owned()),
            ..NotificationConfig::default()
        };
        assert!(bad_ext.validate().is_err());
    }
}
