//! Typed protocol v2 extraction contract shared by Rust and Python.
//!
//! The extraction result is durable metadata only: stable tweet and media
//! identity, sanitized text/profile fields, safe filenames, media transfer
//! types, and an allowlisted subset of HTTP headers. Signed URLs, cookie
//! jars, browser credential paths, filesystem roots, and aria2 transfer
//! state are absent: they belong to a session transfer plan.

mod frames;
mod types;
mod validation;

#[allow(unused_imports)]
pub use types::MAX_TWEET_TEXT_CHARS;
pub use types::{
    DiscoveryCandidate, DiscoveryStats, DownloadResult, DownloadedMediaFile, ExtractionMediaItem,
    ExtractionMediaType, ExtractionQuotedTweet, ExtractionRequestHeader, ExtractionResult,
    REQUIRED_V2_CAPABILITIES, SidecarV2Capability, SidecarV2Command, SidecarV2CommandType,
    SidecarV2Error, SidecarV2Event, SidecarV2EventType,
};
pub use validation::has_required_capabilities;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ProtocolError;

    mod discovery;
    mod download;
    mod extract;
    mod fixtures;
    mod rejection;

    /// A staging directory that is absolute *on the platform running the test*.
    ///
    /// `Path::is_absolute` follows the host rules, so a hard-coded POSIX path is
    /// not absolute on Windows and the fixture would assert the wrong reason for
    /// rejection. Derived from the host temp directory so the fixture stays valid
    /// on every target.
    fn host_absolute_staging_dir() -> String {
        let path = std::env::temp_dir().join("job-1");
        assert!(
            path.is_absolute(),
            "the fixture must be an absolute path on this platform"
        );
        path.to_string_lossy().into_owned()
    }

    fn sample_result() -> ExtractionResult {
        ExtractionResult {
            tweet_id: "123".to_owned(),
            url: "https://x.com/alice/status/123".to_owned(),
            tweet_type: "post".to_owned(),
            text: Some("hello".to_owned()),
            username: Some("alice".to_owned()),
            display_name: Some("Alice".to_owned()),
            created_at: Some("2026-09-08T09:00:00Z".to_owned()),
            user_id: Some("9000".to_owned()),
            reply_to: Some("111".to_owned()),
            quoted_tweet: Some(ExtractionQuotedTweet {
                tweet_id: "987".to_owned(),
                url: "https://x.com/bob/status/987".to_owned(),
                username: Some("bob".to_owned()),
                display_name: Some("Bob".to_owned()),
                user_id: Some("9002".to_owned()),
                text: Some("original".to_owned()),
                created_at: None,
                tweet_type: Some("post".to_owned()),
            }),
            media: vec![ExtractionMediaItem {
                index: 1,
                media_id: Some("m1".to_owned()),
                media_type: ExtractionMediaType::Photo,
                url: "https://cdn.example/1.jpg".to_owned(),
                filename: "01.jpg".to_owned(),
                mime_type: Some("image/jpeg".to_owned()),
            }],
            request_headers: vec![ExtractionRequestHeader {
                name: "Referer".to_owned(),
                value: "https://x.com/".to_owned(),
            }],
        }
    }

    fn sample_download() -> DownloadResult {
        DownloadResult {
            tweet_id: "123".to_owned(),
            url: "https://x.com/alice/status/123".to_owned(),
            media: vec![DownloadedMediaFile {
                index: 1,
                media_id: Some("media-01".to_owned()),
                media_type: ExtractionMediaType::Photo,
                filename: "01.jpg".to_owned(),
                relative_path: "01.jpg".to_owned(),
                size_bytes: 2048,
                mime_type: Some("image/jpeg".to_owned()),
            }],
            result: Some(sample_result()),
        }
    }
}
