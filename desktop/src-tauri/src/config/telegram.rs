use serde::{Deserialize, Serialize};
use xarchive_telegram::{
    EndpointMode, SecretStore, SecretStoreError, TELEGRAM_CLOUD_API_BASE, TelegramEndpoint,
    UploadMode,
};

use super::network::{MAX_NETWORK_TIMEOUT_SECONDS, MIN_NETWORK_TIMEOUT_SECONDS};

/// Secret-store key of the bot token. The value never enters the config
/// document, SQLite, logs or frontend state (plan TG-01).
#[allow(dead_code)] // Consumed by the Telegram settings surface (Batch B).
pub const TELEGRAM_BOT_TOKEN_KEY: &str = "telegram.bot_token";

/// Last verified Bot API server capability record (plan TG-01/TG-06).
///
/// It is only valid for the exact endpoint it was verified against, so any
/// endpoint, bot or configuration change invalidates it.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ts_rs::TS)]
pub struct VerifiedTelegramCapability {
    pub endpoint_mode: EndpointMode,
    pub api_base: String,
    pub verified_at: String,
    pub server_version: Option<String>,
    /// Server-reported upload ceiling in bytes: a capability ceiling, never a
    /// per-media-type guarantee.
    #[ts(type = "number | null")]
    pub max_upload_bytes: Option<u64>,
}

/// Planned authorization policy for pending plans after a verified same-bot
/// rotation. Runtime credential activation/resume behavior is not wired yet.
/// This does not enable Telegram or authorize retrying unknown outcomes.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
pub enum CredentialRotationResumePolicy {
    #[default]
    Automatic,
    Confirm,
}

/// Non-sensitive Telegram configuration (plan TG-01).
///
/// There is deliberately no token field: the bot token lives in the
/// `SecretStore` and the UI only ever sees a presence flag.
#[derive(Clone, Debug, Deserialize, Serialize, ts_rs::TS)]
pub struct TelegramConfig {
    /// Durable safety latch: only the migration command may clear it.
    #[serde(default)]
    pub migration_pending: bool,
    /// Off by default: automatic sending requires an explicit opt-in.
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub endpoint_mode: EndpointMode,
    #[serde(
        default = "default_telegram_api_base",
        alias = "api_base_url",
        deserialize_with = "deserialize_telegram_api_base"
    )]
    pub api_base: String,
    #[serde(default)]
    pub chat_id: String,
    #[serde(default)]
    #[ts(type = "number | null")]
    pub message_thread_id: Option<i64>,
    #[serde(default)]
    pub auto_send_on_archive: bool,
    /// Off by default: only delete local media files after Telegram confirms delivery.
    #[serde(default)]
    pub delete_local_files_after_confirmed: bool,
    #[serde(default)]
    pub credential_rotation_resume_policy: CredentialRotationResumePolicy,
    #[serde(default)]
    pub upload_mode: UploadMode,
    #[serde(default = "default_telegram_connect_timeout_seconds")]
    #[ts(type = "number")]
    pub connect_timeout_seconds: u64,
    #[serde(default = "default_telegram_upload_processing_timeout_seconds")]
    #[ts(type = "number")]
    pub upload_processing_timeout_seconds: u64,
    #[serde(default)]
    pub capability: Option<VerifiedTelegramCapability>,
    /// Incremented on every settings change; queued outbox items bind to the
    /// value they were queued under so an edit cannot silently redirect them
    /// (plan TG-06).
    #[serde(default = "default_telegram_revision")]
    #[ts(type = "number")]
    pub revision: i64,
}

/// Frontend-facing Telegram settings (plan TG-06): a presence flag instead of
/// the token, so no surface can read the secret back.
#[allow(dead_code)] // Serialized by the Telegram settings command (Batch B).
#[derive(Clone, Debug, Serialize, ts_rs::TS)]
pub struct TelegramSettings {
    pub migration_pending: bool,
    pub enabled: bool,
    pub endpoint_mode: EndpointMode,
    pub api_base: String,
    pub chat_id: String,
    #[ts(type = "number | null")]
    pub message_thread_id: Option<i64>,
    pub auto_send_on_archive: bool,
    pub delete_local_files_after_confirmed: bool,
    pub credential_rotation_resume_policy: CredentialRotationResumePolicy,
    pub upload_mode: UploadMode,
    pub bot_token_present: bool,
    pub capability_verified: bool,
    #[ts(type = "number")]
    pub connect_timeout_seconds: u64,
    #[ts(type = "number")]
    pub upload_processing_timeout_seconds: u64,
    #[ts(type = "number")]
    pub max_upload_bytes: u64,
    #[ts(type = "number")]
    pub revision: i64,
}

fn default_telegram_api_base() -> String {
    TELEGRAM_CLOUD_API_BASE.to_owned()
}

fn deserialize_telegram_api_base<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let raw = String::deserialize(deserializer)?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        Ok(default_telegram_api_base())
    } else {
        Ok(trimmed.to_owned())
    }
}

pub fn telegram_max_upload_bytes(mode: EndpointMode) -> u64 {
    match mode {
        EndpointMode::Cloud => xarchive_telegram::TELEGRAM_CLOUD_UPLOAD_MAX_BYTES,
        EndpointMode::Local => xarchive_telegram::TELEGRAM_LOCAL_UPLOAD_MAX_BYTES,
    }
}

fn default_telegram_connect_timeout_seconds() -> u64 {
    10
}

fn default_telegram_upload_processing_timeout_seconds() -> u64 {
    300
}

fn default_telegram_revision() -> i64 {
    1
}

impl Default for TelegramConfig {
    fn default() -> Self {
        Self {
            migration_pending: false,
            enabled: false,
            endpoint_mode: EndpointMode::Cloud,
            api_base: default_telegram_api_base(),
            chat_id: String::new(),
            message_thread_id: None,
            auto_send_on_archive: false,
            delete_local_files_after_confirmed: false,
            credential_rotation_resume_policy: CredentialRotationResumePolicy::Automatic,
            upload_mode: UploadMode::Display,
            connect_timeout_seconds: default_telegram_connect_timeout_seconds(),
            upload_processing_timeout_seconds: default_telegram_upload_processing_timeout_seconds(),
            capability: None,
            revision: default_telegram_revision(),
        }
    }
}

#[allow(dead_code)] // Consumed by the Telegram settings surface (Batch B).
impl TelegramConfig {
    /// The validated endpoint contract. Cloud requires HTTPS; `local` requires
    /// an explicit loopback HTTP address with a port (plan TG-01).
    pub fn endpoint(&self) -> Result<TelegramEndpoint, String> {
        let base = if self.api_base.trim().is_empty() {
            TELEGRAM_CLOUD_API_BASE
        } else {
            self.api_base.as_str()
        };
        TelegramEndpoint::parse(self.endpoint_mode, base).map_err(|error| {
            let redacted =
                xarchive_core::redact_query_secrets(&xarchive_core::redact_url_credentials(base));
            format!("telegram.api_base ({redacted}): {error}")
        })
    }

    /// Whether a verified capability record still applies to this endpoint.
    pub fn capability_matches(&self) -> bool {
        self.capability.as_ref().is_some_and(|capability| {
            capability.endpoint_mode == self.endpoint_mode
                && capability.api_base.trim_end_matches('/') == self.api_base.trim_end_matches('/')
        })
    }

    /// Record a settings change: the revision advances, which binds newly
    /// queued items to the new settings, and the capability record is dropped
    /// because it described the previous configuration.
    pub fn record_settings_change(&mut self) {
        self.revision = self.revision.saturating_add(1);
        self.capability = None;
    }

    /// Validate a proposed token, then replace the stored credential without
    /// exposing either value to configuration or frontend state. A failed
    /// verification leaves the current token untouched; the platform adapter
    /// must provide an atomic replacement for store-level failure guarantees.
    pub fn replace_bot_token(
        &self,
        store: &mut dyn SecretStore,
        candidate: &str,
        verify: impl FnOnce(&str) -> Result<String, String>,
    ) -> Result<String, String> {
        let candidate = candidate.trim();
        if candidate.is_empty() {
            return Err("telegram bot token must not be empty".to_owned());
        }
        let verified_identity = verify(candidate)?;
        if verified_identity.trim().is_empty() {
            return Err("telegram bot identity verification returned an empty identity".to_owned());
        }
        store
            .set(TELEGRAM_BOT_TOKEN_KEY, candidate)
            .map_err(|error| match error {
                SecretStoreError::Unavailable(reason) => {
                    format!("telegram secret store unavailable: {reason}")
                }
                SecretStoreError::AccessDenied(reason) => {
                    format!("telegram secret store access denied: {reason}")
                }
                other => other.to_string(),
            })?;
        Ok(verified_identity)
    }

    /// Remove the stored bot token. No plaintext fallback is written.
    pub fn delete_bot_token(&self, store: &mut dyn SecretStore) -> Result<(), String> {
        store
            .delete(TELEGRAM_BOT_TOKEN_KEY)
            .map_err(|error| match error {
                SecretStoreError::Unavailable(reason) => {
                    format!("telegram secret store unavailable: {reason}")
                }
                SecretStoreError::AccessDenied(reason) => {
                    format!("telegram secret store access denied: {reason}")
                }
                other => other.to_string(),
            })
    }

    /// Whether a bot token is currently stored, without reading its value.
    pub fn bot_token_present(&self, store: &mut dyn SecretStore) -> Result<bool, String> {
        match store.get(TELEGRAM_BOT_TOKEN_KEY) {
            Ok(Some(value)) => Ok(!value.is_empty()),
            Ok(None) => Ok(false),
            Err(SecretStoreError::Unavailable(reason)) => {
                Err(format!("telegram secret store unavailable: {reason}"))
            }
            Err(SecretStoreError::AccessDenied(reason)) => {
                Err(format!("telegram secret store access denied: {reason}"))
            }
            Err(other) => Err(other.to_string()),
        }
    }

    /// The frontend-facing projection of these settings.
    pub fn settings(&self, bot_token_present: bool) -> TelegramSettings {
        TelegramSettings {
            migration_pending: self.migration_pending,
            enabled: self.enabled,
            endpoint_mode: self.endpoint_mode,
            api_base: self.api_base.clone(),
            chat_id: self.chat_id.clone(),
            message_thread_id: self.message_thread_id,
            auto_send_on_archive: self.auto_send_on_archive,
            delete_local_files_after_confirmed: self.delete_local_files_after_confirmed,
            credential_rotation_resume_policy: self.credential_rotation_resume_policy,
            upload_mode: self.upload_mode,
            bot_token_present,
            capability_verified: self.capability_matches(),
            connect_timeout_seconds: self.connect_timeout_seconds,
            upload_processing_timeout_seconds: self.upload_processing_timeout_seconds,
            max_upload_bytes: telegram_max_upload_bytes(self.endpoint_mode),
            revision: self.revision,
        }
    }

    /// Validate the Telegram section. A disabled section is always valid — a
    /// document written before these keys existed must keep loading as
    /// disabled rather than fail.
    pub fn validate(&self) -> Result<(), String> {
        for (field, value) in [
            ("connect_timeout_seconds", self.connect_timeout_seconds),
            (
                "upload_processing_timeout_seconds",
                self.upload_processing_timeout_seconds,
            ),
        ] {
            if !(MIN_NETWORK_TIMEOUT_SECONDS..=MAX_NETWORK_TIMEOUT_SECONDS).contains(&value) {
                return Err(format!(
                    "telegram.{field} must be between {MIN_NETWORK_TIMEOUT_SECONDS} and {MAX_NETWORK_TIMEOUT_SECONDS} seconds"
                ));
            }
        }
        if !self.enabled {
            return Ok(());
        }
        if self.chat_id.trim().is_empty() {
            return Err("telegram.chat_id is required when Telegram is enabled".to_owned());
        }
        self.endpoint().map(|_| ())
    }
}
