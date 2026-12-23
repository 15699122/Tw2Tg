//! Pure scheduling, jitter, backoff, lookback, and error classification rules
//! for Watch mode.

use crate::clock::{format_epoch_seconds, parse_epoch_seconds};

pub const MAX_BACKOFF_MINUTES: u32 = 240;
pub const QUEUE_PAUSED_DEFER_MINUTES: u32 = 5;
pub const PAUSED_REASON_AUTH_REQUIRED: &str = "AUTH_REQUIRED";
pub const PAUSED_REASON_MAX_FAILURES: &str = "MAX_FAILURES";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WatchErrorClass {
    /// Cookie expired / 401 / 403 — circuit-break target immediately.
    AuthRequired,
    /// 429 / rate-limited — apply exponential backoff and pause on threshold.
    RateLimited,
    /// Transient network/sidecar error — apply exponential backoff.
    Transient,
}

/// Classify a discovery/dispatch failure into Watch circuit-breaker buckets.
pub fn classify_watch_error(code: Option<&str>, message: Option<&str>) -> WatchErrorClass {
    let code_upper = code.unwrap_or_default().to_ascii_uppercase();
    let msg_upper = message.unwrap_or_default().to_ascii_uppercase();

    if code_upper.contains("AUTH_REQUIRED")
        || code_upper.contains("UNAUTHORIZED")
        || code_upper.contains("FORBIDDEN")
        || msg_upper.contains("AUTH_REQUIRED")
        || msg_upper.contains("HTTP 401")
        || msg_upper.contains("HTTP 403")
        || msg_upper.contains(" 401 ")
        || msg_upper.contains(" 403 ")
        || msg_upper.contains("STATUS 401")
        || msg_upper.contains("STATUS 403")
        || msg_upper.contains("UNAUTHORIZED")
        || msg_upper.contains("FORBIDDEN")
        || msg_upper.contains("COOKIES")
            && (msg_upper.contains("EXPIRED") || msg_upper.contains("INVALID"))
    {
        return WatchErrorClass::AuthRequired;
    }

    if code_upper.contains("RATE_LIMIT")
        || code_upper.contains("429")
        || msg_upper.contains("RATE_LIMIT")
        || msg_upper.contains("RATE LIMIT")
        || msg_upper.contains("TOO MANY REQUESTS")
        || msg_upper.contains("HTTP 429")
        || msg_upper.contains(" 429 ")
        || msg_upper.contains("STATUS 429")
    {
        return WatchErrorClass::RateLimited;
    }

    WatchErrorClass::Transient
}

/// Compute the incremental `since` boundary by subtracting a lookback buffer
/// from `last_checked_at`, preventing missed tweets from timeline propagation
/// lag or clock skew.
pub fn compute_since_cutoff(
    last_checked_at: Option<&str>,
    lookback_buffer_minutes: u32,
) -> Option<String> {
    let epoch = parse_epoch_seconds(last_checked_at?)?;
    let buffered = epoch.saturating_sub(i64::from(lookback_buffer_minutes) * 60);
    Some(format_epoch_seconds(buffered))
}

/// Compute the next interval in seconds with `±jitter_ratio_percent` applied.
/// `jitter_unit_signed` must be in `[-1.0, 1.0]`.
pub fn compute_next_interval_seconds(
    interval_minutes: u32,
    jitter_ratio_percent: u32,
    jitter_unit_signed: f64,
) -> i64 {
    let base_seconds = i64::from(interval_minutes.max(1)) * 60;
    let clamped_unit = jitter_unit_signed.clamp(-1.0, 1.0);
    let ratio = f64::from(jitter_ratio_percent.min(50)) / 100.0;
    let delta = ((base_seconds as f64) * ratio * clamped_unit).round() as i64;
    (base_seconds + delta).max(60)
}

/// Draw a uniform-ish signed jitter value in `[-1.0, 1.0]` using OS entropy.
pub fn random_jitter_unit() -> f64 {
    let mut bytes = [0_u8; 8];
    if getrandom::fill(&mut bytes).is_err() {
        return 0.0;
    }
    let raw = u64::from_le_bytes(bytes);
    let unit = (raw as f64) / (u64::MAX as f64);
    (unit * 2.0) - 1.0
}

/// Exponential failure backoff in minutes: `base * 2^(failures - 1)`, capped at
/// [`MAX_BACKOFF_MINUTES`] (240m).
pub fn compute_backoff_minutes(base_minutes: u32, consecutive_failures: u32) -> u32 {
    let shift = consecutive_failures.saturating_sub(1).min(8);
    let factor = 1_u32.checked_shl(shift).unwrap_or(u32::MAX);
    base_minutes
        .max(1)
        .saturating_mul(factor)
        .min(MAX_BACKOFF_MINUTES)
}

/// Add `delay_seconds` to an ISO-8601 UTC timestamp, falling back to epoch 0
/// only if `now_iso` is unparseable.
pub fn add_seconds_iso(now_iso: &str, delay_seconds: i64) -> String {
    let base = parse_epoch_seconds(now_iso).unwrap_or(0);
    format_epoch_seconds(base.saturating_add(delay_seconds))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_auth_rate_limit_and_transient_errors() {
        assert_eq!(
            classify_watch_error(Some("AUTH_REQUIRED"), Some("need login")),
            WatchErrorClass::AuthRequired
        );
        assert_eq!(
            classify_watch_error(None, Some("HTTP 401 Unauthorized")),
            WatchErrorClass::AuthRequired
        );
        assert_eq!(
            classify_watch_error(None, Some("server returned status 403 forbidden")),
            WatchErrorClass::AuthRequired
        );
        assert_eq!(
            classify_watch_error(Some("RATE_LIMITED"), None),
            WatchErrorClass::RateLimited
        );
        assert_eq!(
            classify_watch_error(None, Some("HTTP 429 Too Many Requests")),
            WatchErrorClass::RateLimited
        );
        assert_eq!(
            classify_watch_error(Some("SIDECAR_TIMEOUT"), Some("connection reset")),
            WatchErrorClass::Transient
        );
    }

    #[test]
    fn computes_lookback_jitter_and_exponential_backoff() {
        assert_eq!(
            compute_since_cutoff(Some("2026-12-23T12:00:00Z"), 30).as_deref(),
            Some("2026-12-23T11:30:00Z")
        );
        assert_eq!(compute_since_cutoff(None, 30), None);

        assert_eq!(compute_next_interval_seconds(60, 15, 0.0), 3600);
        assert_eq!(compute_next_interval_seconds(60, 15, 1.0), 4140);
        assert_eq!(compute_next_interval_seconds(60, 15, -1.0), 3060);

        assert_eq!(compute_backoff_minutes(15, 1), 15);
        assert_eq!(compute_backoff_minutes(15, 2), 30);
        assert_eq!(compute_backoff_minutes(15, 3), 60);
        assert_eq!(compute_backoff_minutes(15, 4), 120);
        assert_eq!(compute_backoff_minutes(15, 5), 240);
        assert_eq!(compute_backoff_minutes(15, 10), 240);
    }
}
