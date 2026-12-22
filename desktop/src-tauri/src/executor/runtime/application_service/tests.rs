use super::*;
use crate::config::AutoRetryConfig;
use std::time::Duration;
use xarchive_core::ErrorClass;

#[test]
fn transient_network_error_retries_with_backoff_then_stops() {
    let cfg = AutoRetryConfig {
        enabled: true,
        max_attempts: 3,
        initial_delay_seconds: 5,
        max_delay_seconds: 15,
        pause_queue_on_rate_limit: true,
    };

    assert_eq!(
        evaluate_auto_retry(&cfg, "ARIA2_TIMEOUT", "connection timed out", 0),
        AutoRetryAction::RetryAfter {
            delay: Duration::from_secs(5),
            next_attempt: 1,
            error_class: ErrorClass::NetworkTransient,
        }
    );
    assert_eq!(
        evaluate_auto_retry(&cfg, "HTTP_503", "service unavailable", 1),
        AutoRetryAction::RetryAfter {
            delay: Duration::from_secs(10),
            next_attempt: 2,
            error_class: ErrorClass::NetworkTransient,
        }
    );
    assert_eq!(
        evaluate_auto_retry(&cfg, "TLS_RESET", "tls handshake reset by peer", 2),
        AutoRetryAction::RetryAfter {
            delay: Duration::from_secs(15),
            next_attempt: 3,
            error_class: ErrorClass::NetworkTransient,
        }
    );
    assert_eq!(
        evaluate_auto_retry(&cfg, "TLS_RESET", "tls handshake reset by peer", 3),
        AutoRetryAction::StopAndNotify {
            error_class: ErrorClass::NetworkTransient,
            stop_reason: "max_attempts_exhausted (3)".to_owned(),
            pause_queue: false,
            requires_attention: true,
        }
    );
}

#[test]
fn rate_limit_stops_immediately_and_pauses_queue() {
    let cfg = AutoRetryConfig::default();
    let action = evaluate_auto_retry(&cfg, "HTTP_429", "Too Many Requests", 0);
    assert_eq!(
        action,
        AutoRetryAction::StopAndNotify {
            error_class: ErrorClass::RateLimited,
            stop_reason: "rate_limited_queue_paused".to_owned(),
            pause_queue: true,
            requires_attention: true,
        }
    );

    let paused = pause_download_queue("job-429", ErrorClass::RateLimited, "HTTP 429");
    assert!(paused.paused);
    assert_eq!(paused.error_class.as_deref(), Some("rate_limited"));
    assert!(current_queue_pause_state().paused);

    let resumed = resume_download_queue();
    assert!(!resumed.paused);
    assert!(!current_queue_pause_state().paused);
}

#[test]
fn auth_and_not_found_stop_without_retry() {
    let cfg = AutoRetryConfig::default();
    assert_eq!(
        evaluate_auto_retry(&cfg, "HTTP_401", "cookie expired", 0),
        AutoRetryAction::StopAndNotify {
            error_class: ErrorClass::Authentication,
            stop_reason: "authentication_required".to_owned(),
            pause_queue: false,
            requires_attention: true,
        }
    );
    assert_eq!(
        evaluate_auto_retry(&cfg, "HTTP_404", "tweet deleted", 0),
        AutoRetryAction::StopAndNotify {
            error_class: ErrorClass::NotFound,
            stop_reason: "not_found".to_owned(),
            pause_queue: false,
            requires_attention: true,
        }
    );
}
