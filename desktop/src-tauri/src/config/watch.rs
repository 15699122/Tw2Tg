use serde::{Deserialize, Serialize};

pub const MIN_WATCH_INTERVAL_MINUTES: u32 = 15;
pub const MAX_WATCH_INTERVAL_MINUTES: u32 = 10_080;
pub const DEFAULT_WATCH_INTERVAL_MINUTES: u32 = 60;

pub const MIN_WATCH_MAX_TWEETS_PER_RUN: u32 = 1;
pub const MAX_WATCH_MAX_TWEETS_PER_RUN: u32 = 200;
pub const DEFAULT_WATCH_MAX_TWEETS_PER_RUN: u32 = 50;

pub const MIN_WATCH_STARTUP_DELAY_SECONDS: u64 = 10;
pub const MAX_WATCH_STARTUP_DELAY_SECONDS: u64 = 600;
pub const DEFAULT_WATCH_STARTUP_DELAY_SECONDS: u64 = 90;

pub const MAX_WATCH_JITTER_RATIO_PERCENT: u32 = 50;
pub const DEFAULT_WATCH_JITTER_RATIO_PERCENT: u32 = 15;

pub const MIN_WATCH_MAX_CONSECUTIVE_FAILURES: u32 = 1;
pub const MAX_WATCH_MAX_CONSECUTIVE_FAILURES: u32 = 10;
pub const DEFAULT_WATCH_MAX_CONSECUTIVE_FAILURES: u32 = 3;

pub const MIN_WATCH_BACKOFF_BASE_MINUTES: u32 = 5;
pub const MAX_WATCH_BACKOFF_BASE_MINUTES: u32 = 240;
pub const DEFAULT_WATCH_BACKOFF_BASE_MINUTES: u32 = 15;

pub const MAX_WATCH_LOOKBACK_BUFFER_MINUTES: u32 = 1_440;
pub const DEFAULT_WATCH_LOOKBACK_BUFFER_MINUTES: u32 = 30;

/// Global configuration for scheduled incremental polling (Watch mode).
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ts_rs::TS)]
#[serde(default)]
pub struct WatchConfig {
    pub enabled: bool,
    pub default_interval_minutes: u32,
    pub max_tweets_per_run: u32,
    #[ts(type = "number")]
    pub startup_delay_seconds: u64,
    pub jitter_ratio_percent: u32,
    pub max_consecutive_failures: u32,
    pub backoff_base_minutes: u32,
    pub lookback_buffer_minutes: u32,
}

impl Default for WatchConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            default_interval_minutes: DEFAULT_WATCH_INTERVAL_MINUTES,
            max_tweets_per_run: DEFAULT_WATCH_MAX_TWEETS_PER_RUN,
            startup_delay_seconds: DEFAULT_WATCH_STARTUP_DELAY_SECONDS,
            jitter_ratio_percent: DEFAULT_WATCH_JITTER_RATIO_PERCENT,
            max_consecutive_failures: DEFAULT_WATCH_MAX_CONSECUTIVE_FAILURES,
            backoff_base_minutes: DEFAULT_WATCH_BACKOFF_BASE_MINUTES,
            lookback_buffer_minutes: DEFAULT_WATCH_LOOKBACK_BUFFER_MINUTES,
        }
    }
}

impl WatchConfig {
    pub fn validate(&self) -> Result<(), String> {
        if !(MIN_WATCH_INTERVAL_MINUTES..=MAX_WATCH_INTERVAL_MINUTES)
            .contains(&self.default_interval_minutes)
        {
            return Err(format!(
                "watch.default_interval_minutes must be between {MIN_WATCH_INTERVAL_MINUTES} and {MAX_WATCH_INTERVAL_MINUTES}"
            ));
        }
        if !(MIN_WATCH_MAX_TWEETS_PER_RUN..=MAX_WATCH_MAX_TWEETS_PER_RUN)
            .contains(&self.max_tweets_per_run)
        {
            return Err(format!(
                "watch.max_tweets_per_run must be between {MIN_WATCH_MAX_TWEETS_PER_RUN} and {MAX_WATCH_MAX_TWEETS_PER_RUN}"
            ));
        }
        if !(MIN_WATCH_STARTUP_DELAY_SECONDS..=MAX_WATCH_STARTUP_DELAY_SECONDS)
            .contains(&self.startup_delay_seconds)
        {
            return Err(format!(
                "watch.startup_delay_seconds must be between {MIN_WATCH_STARTUP_DELAY_SECONDS} and {MAX_WATCH_STARTUP_DELAY_SECONDS}"
            ));
        }
        if self.jitter_ratio_percent > MAX_WATCH_JITTER_RATIO_PERCENT {
            return Err(format!(
                "watch.jitter_ratio_percent must be between 0 and {MAX_WATCH_JITTER_RATIO_PERCENT}"
            ));
        }
        if !(MIN_WATCH_MAX_CONSECUTIVE_FAILURES..=MAX_WATCH_MAX_CONSECUTIVE_FAILURES)
            .contains(&self.max_consecutive_failures)
        {
            return Err(format!(
                "watch.max_consecutive_failures must be between {MIN_WATCH_MAX_CONSECUTIVE_FAILURES} and {MAX_WATCH_MAX_CONSECUTIVE_FAILURES}"
            ));
        }
        if !(MIN_WATCH_BACKOFF_BASE_MINUTES..=MAX_WATCH_BACKOFF_BASE_MINUTES)
            .contains(&self.backoff_base_minutes)
        {
            return Err(format!(
                "watch.backoff_base_minutes must be between {MIN_WATCH_BACKOFF_BASE_MINUTES} and {MAX_WATCH_BACKOFF_BASE_MINUTES}"
            ));
        }
        if self.lookback_buffer_minutes > MAX_WATCH_LOOKBACK_BUFFER_MINUTES {
            return Err(format!(
                "watch.lookback_buffer_minutes must be between 0 and {MAX_WATCH_LOOKBACK_BUFFER_MINUTES}"
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_safe_and_valid() {
        let cfg = WatchConfig::default();
        assert!(!cfg.enabled);
        assert_eq!(cfg.default_interval_minutes, 60);
        assert_eq!(cfg.max_tweets_per_run, 50);
        assert_eq!(cfg.startup_delay_seconds, 90);
        assert_eq!(cfg.jitter_ratio_percent, 15);
        assert_eq!(cfg.max_consecutive_failures, 3);
        assert_eq!(cfg.backoff_base_minutes, 15);
        assert_eq!(cfg.lookback_buffer_minutes, 30);
        assert!(cfg.validate().is_ok());
    }

    #[test]
    fn enforces_interval_lower_bound_and_other_ranges() {
        let mut cfg = WatchConfig {
            default_interval_minutes: 14,
            ..WatchConfig::default()
        };
        assert!(cfg.validate().is_err());

        cfg.default_interval_minutes = 15;
        assert!(cfg.validate().is_ok());

        let bad_cases = [
            WatchConfig {
                default_interval_minutes: MAX_WATCH_INTERVAL_MINUTES + 1,
                ..WatchConfig::default()
            },
            WatchConfig {
                max_tweets_per_run: 0,
                ..WatchConfig::default()
            },
            WatchConfig {
                max_tweets_per_run: MAX_WATCH_MAX_TWEETS_PER_RUN + 1,
                ..WatchConfig::default()
            },
            WatchConfig {
                startup_delay_seconds: MIN_WATCH_STARTUP_DELAY_SECONDS - 1,
                ..WatchConfig::default()
            },
            WatchConfig {
                jitter_ratio_percent: MAX_WATCH_JITTER_RATIO_PERCENT + 1,
                ..WatchConfig::default()
            },
            WatchConfig {
                max_consecutive_failures: 0,
                ..WatchConfig::default()
            },
            WatchConfig {
                backoff_base_minutes: MIN_WATCH_BACKOFF_BASE_MINUTES - 1,
                ..WatchConfig::default()
            },
            WatchConfig {
                lookback_buffer_minutes: MAX_WATCH_LOOKBACK_BUFFER_MINUTES + 1,
                ..WatchConfig::default()
            },
        ];
        for bad in bad_cases {
            assert!(bad.validate().is_err(), "expected invalid config: {bad:?}");
        }
    }
}
