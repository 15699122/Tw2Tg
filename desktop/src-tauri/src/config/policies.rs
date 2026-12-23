use serde::{Deserialize, Serialize};

pub const MIN_AUTO_RETRY_MAX_ATTEMPTS: u32 = 1;
pub const MAX_AUTO_RETRY_MAX_ATTEMPTS: u32 = 10;
pub const MIN_AUTO_RETRY_DELAY_SECONDS: u64 = 1;
pub const MAX_AUTO_RETRY_DELAY_SECONDS: u64 = 86_400;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct AutoRetryConfig {
    #[serde(default = "default_auto_retry_enabled")]
    pub enabled: bool,
    #[serde(default = "default_auto_retry_max_attempts")]
    pub max_attempts: u32,
    #[serde(default = "default_auto_retry_initial_delay_seconds")]
    pub initial_delay_seconds: u64,
    #[serde(default = "default_auto_retry_max_delay_seconds")]
    pub max_delay_seconds: u64,
    #[serde(default = "default_auto_retry_pause_queue_on_rate_limit")]
    pub pause_queue_on_rate_limit: bool,
}

fn default_auto_retry_enabled() -> bool {
    true
}
fn default_auto_retry_max_attempts() -> u32 {
    3
}
fn default_auto_retry_initial_delay_seconds() -> u64 {
    5
}
fn default_auto_retry_max_delay_seconds() -> u64 {
    60
}
fn default_auto_retry_pause_queue_on_rate_limit() -> bool {
    true
}

impl Default for AutoRetryConfig {
    fn default() -> Self {
        Self {
            enabled: default_auto_retry_enabled(),
            max_attempts: default_auto_retry_max_attempts(),
            initial_delay_seconds: default_auto_retry_initial_delay_seconds(),
            max_delay_seconds: default_auto_retry_max_delay_seconds(),
            pause_queue_on_rate_limit: default_auto_retry_pause_queue_on_rate_limit(),
        }
    }
}

impl AutoRetryConfig {
    pub fn validate(&self) -> Result<(), String> {
        if !(MIN_AUTO_RETRY_MAX_ATTEMPTS..=MAX_AUTO_RETRY_MAX_ATTEMPTS).contains(&self.max_attempts)
        {
            return Err(format!(
                "auto_retry.max_attempts must be between {MIN_AUTO_RETRY_MAX_ATTEMPTS} and {MAX_AUTO_RETRY_MAX_ATTEMPTS}"
            ));
        }
        if !(MIN_AUTO_RETRY_DELAY_SECONDS..=MAX_AUTO_RETRY_DELAY_SECONDS)
            .contains(&self.initial_delay_seconds)
        {
            return Err(format!(
                "auto_retry.initial_delay_seconds must be between {MIN_AUTO_RETRY_DELAY_SECONDS} and {MAX_AUTO_RETRY_DELAY_SECONDS}"
            ));
        }
        if !(MIN_AUTO_RETRY_DELAY_SECONDS..=MAX_AUTO_RETRY_DELAY_SECONDS)
            .contains(&self.max_delay_seconds)
        {
            return Err(format!(
                "auto_retry.max_delay_seconds must be between {MIN_AUTO_RETRY_DELAY_SECONDS} and {MAX_AUTO_RETRY_DELAY_SECONDS}"
            ));
        }
        if self.max_delay_seconds < self.initial_delay_seconds {
            return Err(
                "auto_retry.max_delay_seconds must be greater than or equal to initial_delay_seconds"
                    .to_owned(),
            );
        }
        Ok(())
    }

    pub fn retry_policy(&self) -> xarchive_core::RetryPolicy {
        xarchive_core::RetryPolicy {
            max_attempts: if self.enabled { self.max_attempts } else { 0 },
            base_delay: std::time::Duration::from_secs(self.initial_delay_seconds),
            max_delay: std::time::Duration::from_secs(self.max_delay_seconds),
        }
    }
}

pub const MAX_CUSTOM_SOUND_BYTES: u64 = 10 * 1024 * 1024;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct NotificationConfig {
    pub sound_enabled: bool,
    pub sound_source: String,
    pub custom_sound_path: Option<String>,
    pub sound_volume: u8,
    pub desktop_toast_enabled: bool,
    pub notify_on_complete: bool,
    pub notify_on_attention: bool,
    pub suppress_when_focused: bool,
}

impl Default for NotificationConfig {
    fn default() -> Self {
        Self {
            sound_enabled: false,
            sound_source: "builtin".to_owned(),
            custom_sound_path: None,
            sound_volume: 70,
            desktop_toast_enabled: true,
            notify_on_complete: true,
            notify_on_attention: true,
            suppress_when_focused: true,
        }
    }
}

impl NotificationConfig {
    pub fn validate(&mut self) -> Result<(), String> {
        let source = self.sound_source.trim().to_ascii_lowercase();
        if source != "builtin" && source != "custom" {
            return Err(format!(
                "unsupported notification.sound_source '{}': expected 'builtin' or 'custom'",
                self.sound_source
            ));
        }
        self.sound_source = source;

        if self.sound_volume > 100 {
            return Err("notification.sound_volume must be between 0 and 100".to_owned());
        }

        if let Some(raw_path) = self.custom_sound_path.as_deref() {
            let trimmed = raw_path.trim();
            if trimmed.is_empty() {
                self.custom_sound_path = None;
            } else {
                let lower = trimmed.to_ascii_lowercase();
                if !(lower.ends_with(".wav") || lower.ends_with(".mp3") || lower.ends_with(".ogg"))
                {
                    return Err(
                        "notification.custom_sound_path must end with .wav, .mp3, or .ogg"
                            .to_owned(),
                    );
                }
                self.custom_sound_path = Some(trimmed.to_owned());
            }
        }
        Ok(())
    }
}
