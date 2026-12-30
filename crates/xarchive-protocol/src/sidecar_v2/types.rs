use serde::{Deserialize, Serialize};

use super::validation::Sanitizer;

pub const MAX_TWEET_TEXT_CHARS: usize = 32_768;
pub const MAX_KNOWN_TWEET_IDS: usize = 2_000;

/// Capabilities advertised by the v2 `hello -> ready` handshake.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SidecarV2Capability {
    ExtractMedia,
    DownloadMedia,
    CancelActiveExtraction,
    StructuredMediaPlan,
    AccountDiscovery,
}

/// Required capabilities for every production v2 worker.
pub const REQUIRED_V2_CAPABILITIES: [SidecarV2Capability; 5] = [
    SidecarV2Capability::ExtractMedia,
    SidecarV2Capability::DownloadMedia,
    SidecarV2Capability::CancelActiveExtraction,
    SidecarV2Capability::StructuredMediaPlan,
    SidecarV2Capability::AccountDiscovery,
];

/// v2 worker commands. There is intentionally no v1 `download` fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SidecarV2CommandType {
    Hello,
    Extract,
    Download,
    Discover,
    Cancel,
    Shutdown,
}

/// Typed v2 worker events. `extracted` carries a durable extraction result;
/// `candidate` carries one account-discovery candidate; `download_completed`
/// carries a durable full-download result written under the job staging
/// directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SidecarV2EventType {
    Ready,
    ExtractionStarted,
    Extracted,
    DownloadStarted,
    DownloadCompleted,
    DiscoveryStarted,
    Candidate,
    DiscoveryCompleted,
    Cancelled,
    Failed,
    Log,
}

/// Structured error payload reused by `failed` events.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SidecarV2Error {
    pub error_code: String,
    pub error_message: String,
}

impl SidecarV2Error {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            error_code: Sanitizer::redacted_code(code.into()),
            error_message: Sanitizer::bounded_message(message.into()),
        }
    }
}

/// One media reference produced by extraction-only work.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtractionMediaItem {
    pub index: u32,
    pub media_id: Option<String>,
    pub media_type: ExtractionMediaType,
    pub url: String,
    pub filename: String,
    pub mime_type: Option<String>,
}

/// Media transfer classification used by the future aria2-only driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtractionMediaType {
    Photo,
    Video,
    Unknown,
}

/// Request-scoped HTTP headers forwarded into a later media transfer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtractionRequestHeader {
    pub name: String,
    pub value: String,
}

/// One downloaded media file recorded by a gallery-dl full download.
///
/// The path stays relative to the job staging root: supervisor and archive
/// code re-anchor it before touching disk. Downloads never return absolute
/// paths, parent traversal, signed URLs or other session transfer state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DownloadedMediaFile {
    pub index: u32,
    pub media_id: Option<String>,
    pub media_type: ExtractionMediaType,
    pub filename: String,
    pub relative_path: String,
    pub size_bytes: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
}

/// Durable result produced by one gallery-dl full download.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DownloadResult {
    pub tweet_id: String,
    pub url: String,
    pub media: Vec<DownloadedMediaFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<ExtractionResult>,
}

/// Quoted-tweet reference carried by one durable extraction result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtractionQuotedTweet {
    pub tweet_id: String,
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tweet_type: Option<String>,
}

/// One tweet candidate produced by account discovery.
///
/// Discovery never yields media transfer facts: it only identifies durable
/// Tweet candidates (stable id, canonical-ish URL, creation time, media
/// presence) so Rust can persist, filter, and dispatch archive jobs.
/// Structured diagnostics emitted by sidecar discovery completion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiscoveryStats {
    pub raw_records: u64,
    pub parsed_records: u64,
    pub rejected_records: u64,
    pub filtered_records: u64,
    pub emitted_candidates: u64,
    pub stop_reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiscoveryCandidate {
    pub tweet_id: String,
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    pub tweet_type: String,
    pub is_repost: bool,
    pub has_media: bool,
    pub media_count: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
}

/// Durable metadata returned by one v2 `extract` command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtractionResult {
    pub tweet_id: String,
    pub url: String,
    pub tweet_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Stable numeric X user id of the tweet author, when the extractor
    /// exposes one. Never a username or a browser-derived placeholder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// Numeric id of the tweet this tweet replies to, when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,
    /// Quoted-tweet reference, when the extractor exposes enough data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quoted_tweet: Option<ExtractionQuotedTweet>,
    #[serde(default)]
    pub media: Vec<ExtractionMediaItem>,
    #[serde(default)]
    pub request_headers: Vec<ExtractionRequestHeader>,
}

/// A v2 command. Unknown JSON fields are rejected at the schema boundary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SidecarV2Command {
    pub protocol_version: u32,
    pub request_id: String,
    pub cmd: SidecarV2CommandType,
    pub job_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub browser: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    /// Path to an ephemeral or user-configured Netscape `cookies.txt` file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cookies_file: Option<String>,
    /// Absolute job staging directory. Only `download` may carry it: the
    /// worker writes media bytes there directly, so both sides must agree on
    /// one directory. Extraction-only commands never receive it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub staging_dir: Option<String>,
    /// User-supplied gallery-dl argv entries for this download only. Rust is
    /// responsible for policy validation; the worker preserves each entry as
    /// one argv element and never interprets it as a shell fragment.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub user_args: Vec<String>,
    /// Optional account-mode early-stop Snowflake watermark (`discover` only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_after_tweet_id: Option<String>,
    /// Optional account-mode early-stop ISO-8601 UTC cutoff (`discover` only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_before_created_at: Option<String>,
    /// Optional known tweet IDs for bookmarks-mode consecutive-hit early-stop (`discover` only).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub known_tweet_ids: Vec<String>,
    /// Optional consecutive known-ID hit threshold for bookmarks early-stop (`discover` only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consecutive_known_stop: Option<u32>,
    /// Optional hard cap on emitted discovery candidates (`discover` only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_candidates: Option<u32>,
    /// Optional cap on *unknown* (not in `known_tweet_ids`) candidates for
    /// bookmarks historical backfill (`discover` only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_new_candidates: Option<u32>,
}

/// A v2 event. Unknown JSON fields are rejected at the schema boundary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SidecarV2Event {
    pub protocol_version: u32,
    pub event: SidecarV2EventType,
    pub job_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<Vec<SidecarV2Capability>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<ExtractionResult>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub candidate: Option<DiscoveryCandidate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download: Option<DownloadResult>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub candidates_found: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discovery_stats: Option<DiscoveryStats>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}
