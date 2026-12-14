//! Cross-platform retry policy primitives.

use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorClass {
    Authentication,
    RateLimited,
    NetworkTransient,
    Network,
    Temporary,
    NotFound,
    InvalidInput,
    Permanent,
}

impl ErrorClass {
    pub const fn is_retryable(self) -> bool {
        matches!(
            self,
            Self::NetworkTransient | Self::Network | Self::Temporary
        )
    }

    pub const fn should_pause_queue(self) -> bool {
        matches!(self, Self::RateLimited)
    }

    pub const fn requires_attention(self) -> bool {
        matches!(
            self,
            Self::RateLimited | Self::Authentication | Self::NotFound | Self::Permanent
        )
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Authentication => "authentication",
            Self::RateLimited => "rate_limited",
            Self::NetworkTransient => "network_transient",
            Self::Network => "network",
            Self::Temporary => "temporary",
            Self::NotFound => "not_found",
            Self::InvalidInput => "invalid_input",
            Self::Permanent => "permanent",
        }
    }
}

/// Classify an execution error code and message into a retry/attention class.
pub fn classify_error(error_code: &str, error_message: &str) -> ErrorClass {
    let code = error_code.trim().to_ascii_uppercase();
    let msg = error_message.trim().to_ascii_lowercase();

    if code.contains("RATE_LIMIT")
        || code.contains("TOO_MANY_REQUESTS")
        || code == "HTTP_429"
        || msg.contains("429")
        || msg.contains("rate limit")
        || msg.contains("rate-limit")
        || msg.contains("too many requests")
        || msg.contains("限流")
    {
        return ErrorClass::RateLimited;
    }

    if code.contains("AUTH")
        || code.contains("COOKIE")
        || code.contains("UNAUTHORIZED")
        || code.contains("FORBIDDEN")
        || code == "HTTP_401"
        || code == "HTTP_403"
        || msg.contains("401")
        || msg.contains("403")
        || msg.contains("unauthorized")
        || msg.contains("forbidden")
        || msg.contains("cookie")
        || msg.contains("login required")
        || msg.contains("not authorized")
    {
        return ErrorClass::Authentication;
    }

    if code.contains("NOT_FOUND")
        || code == "HTTP_404"
        || msg.contains("404")
        || msg.contains("not found")
        || msg.contains("no status found")
        || msg.contains("does not exist")
        || msg.contains("deleted")
    {
        return ErrorClass::NotFound;
    }

    if code.contains("TIMEOUT")
        || code.contains("TIMED_OUT")
        || code.contains("NETWORK")
        || code.contains("TLS")
        || code.contains("SSL")
        || code.contains("ARIA2")
        || code.contains("TRANSIENT")
        || code.contains("CONNECTION")
        || code.starts_with("HTTP_5")
        || msg.contains("timeout")
        || msg.contains("timed out")
        || msg.contains("connection reset")
        || msg.contains("reset by peer")
        || msg.contains("connection refused")
        || msg.contains("connection closed")
        || msg.contains("broken pipe")
        || msg.contains("tls")
        || msg.contains("ssl")
        || msg.contains("dns")
        || msg.contains("unexpected eof")
        || msg.contains("aria2")
        || msg.contains("500")
        || msg.contains("502")
        || msg.contains("503")
        || msg.contains("504")
        || msg.contains("temporarily unavailable")
    {
        return ErrorClass::NetworkTransient;
    }

    if code.contains("INVALID") || code.contains("PROTOCOL_ERROR") {
        return ErrorClass::InvalidInput;
    }

    ErrorClass::Permanent
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub base_delay: Duration,
    pub max_delay: Duration,
}

impl RetryPolicy {
    pub const fn conservative() -> Self {
        Self {
            max_attempts: 5,
            base_delay: Duration::from_secs(2),
            max_delay: Duration::from_secs(300),
        }
    }

    pub const fn allows(self, class: ErrorClass, attempt: u32) -> bool {
        class.is_retryable() && attempt < self.max_attempts
    }

    pub fn delay(self, attempt: u32) -> Duration {
        let exponent = attempt.min(31);
        let multiplier = 1_u64 << exponent;
        let delay = self.base_delay.saturating_mul(multiplier as u32);
        delay.min(self.max_delay)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryDecision {
    pub retry: bool,
    pub delay: Duration,
}

pub fn decide_retry(policy: RetryPolicy, class: ErrorClass, attempt: u32) -> RetryDecision {
    RetryDecision {
        retry: policy.allows(class, attempt),
        delay: policy.delay(attempt),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retries_only_transient_failures_within_budget() {
        let policy = RetryPolicy::conservative();
        assert!(decide_retry(policy, ErrorClass::NetworkTransient, 0).retry);
        assert!(decide_retry(policy, ErrorClass::Network, 0).retry);
        assert!(!decide_retry(policy, ErrorClass::RateLimited, 0).retry);
        assert!(!decide_retry(policy, ErrorClass::Authentication, 0).retry);
        assert!(!decide_retry(policy, ErrorClass::NotFound, 0).retry);
        assert!(!decide_retry(policy, ErrorClass::Permanent, 0).retry);
        assert!(!decide_retry(policy, ErrorClass::NetworkTransient, 5).retry);
    }

    #[test]
    fn classifies_errors_by_code_and_message() {
        assert_eq!(
            classify_error("HTTP_429", "Too Many Requests"),
            ErrorClass::RateLimited
        );
        assert!(ErrorClass::RateLimited.should_pause_queue());
        assert!(ErrorClass::RateLimited.requires_attention());

        assert_eq!(
            classify_error("SIDECAR_ERROR", "HTTP 401 Unauthorized: cookie expired"),
            ErrorClass::Authentication
        );
        assert!(ErrorClass::Authentication.requires_attention());

        assert_eq!(
            classify_error("EXTRACTION_FAILED", "404 Not Found: tweet deleted"),
            ErrorClass::NotFound
        );
        assert_eq!(
            classify_error("ARIA2_TRANSFER_FAILED", "TLS handshake timed out"),
            ErrorClass::NetworkTransient
        );
        assert_eq!(
            classify_error("HTTP_503", "Service Unavailable"),
            ErrorClass::NetworkTransient
        );
        assert_eq!(
            classify_error("UNKNOWN_FATAL", "disk write permission denied"),
            ErrorClass::Permanent
        );
    }

    #[test]
    fn caps_exponential_delay() {
        let policy = RetryPolicy {
            max_attempts: 10,
            base_delay: Duration::from_secs(2),
            max_delay: Duration::from_secs(5),
        };
        assert_eq!(policy.delay(0), Duration::from_secs(2));
        assert_eq!(policy.delay(1), Duration::from_secs(4));
        assert_eq!(policy.delay(2), Duration::from_secs(5));
    }
}
