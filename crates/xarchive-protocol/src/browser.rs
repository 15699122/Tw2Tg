use serde::{Deserialize, Serialize};

use crate::{PROTOCOL_VERSION, ProtocolError};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(tag = "message_type", rename_all = "snake_case")]
pub enum BrowserRequest {
    ArchiveRequest {
        protocol_version: u32,
        request_id: String,
        tweet: BrowserTweet,
    },
    QueryStatus {
        protocol_version: u32,
        request_id: String,
        tweet_ids: Vec<String>,
    },
    AccountBatchRequest {
        protocol_version: u32,
        request_id: String,
        username: String,
        profile_url: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cookies_txt: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        since: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        limit: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        include_reposts: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        media_kind: Option<String>,
    },
    CookiesSnapshot {
        protocol_version: u32,
        request_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cookies_txt: Option<String>,
    },
    AccountBatchDiscoveryChunk {
        protocol_version: u32,
        request_id: String,
        batch_id: String,
        candidates: Vec<BrowserDiscoveredCandidate>,
        has_more: bool,
    },
    AccountBatchDiscoveryComplete {
        protocol_version: u32,
        request_id: String,
        batch_id: String,
        total_discovered: u64,
        stopped_reason: String,
    },
    AccountBatchDiscoveryFailed {
        protocol_version: u32,
        request_id: String,
        batch_id: String,
        error_code: String,
        error_message: String,
    },
    QueryAccountSummary {
        protocol_version: u32,
        request_id: String,
        username: String,
    },
    ListCommonTags {
        protocol_version: u32,
        request_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        limit: Option<u32>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(tag = "message_type", rename_all = "snake_case")]
pub enum BrowserResponse {
    ArchiveStatus {
        protocol_version: u32,
        request_id: String,
        tweet_id: String,
        job_id: Option<String>,
        state: String,
        progress: Option<serde_json::Value>,
    },
    ArchiveStatusBatch {
        protocol_version: u32,
        request_id: String,
        statuses: Vec<BrowserArchiveStatus>,
    },
    AccountBatchAccepted {
        protocol_version: u32,
        request_id: String,
        username: String,
        profile_url: String,
    },
    CookiesRequest {
        protocol_version: u32,
        request_id: String,
    },
    CookiesAccepted {
        protocol_version: u32,
        request_id: String,
    },
    StartAccountBatchDiscovery {
        protocol_version: u32,
        request_id: String,
        batch_id: String,
        username: String,
        profile_url: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        since: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        until: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        limit: Option<u64>,
    },
    StopAccountBatchDiscovery {
        protocol_version: u32,
        request_id: String,
        batch_id: String,
        reason: String,
    },
    AccountBatchDiscoveryAck {
        protocol_version: u32,
        request_id: String,
        batch_id: String,
        accepted_count: u64,
    },
    AccountSummary {
        protocol_version: u32,
        request_id: String,
        username: String,
        last_archived_at: Option<String>,
        archived_count: u64,
    },
    CommonTags {
        protocol_version: u32,
        request_id: String,
        tags: Vec<String>,
    },
    Error {
        protocol_version: u32,
        request_id: Option<String>,
        error_code: String,
        error_message: String,
        retryable: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BrowserTweet {
    pub tweet_id: String,
    pub url: String,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default = "default_tweet_type")]
    pub tweet_type: String,
    #[serde(default)]
    pub reply_to: Option<String>,
    /// The tweet quoted by this tweet, if the DOM exposes enough nested data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quoted_tweet: Option<Box<BrowserTweet>>,
    /// Optional user-supplied tags from the browser extension (backward-compatible).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BrowserArchiveStatus {
    pub tweet_id: String,
    pub job_id: Option<String>,
    pub state: String,
    pub progress: Option<serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BrowserDiscoveredMedia {
    pub url: String,
    #[serde(default = "default_media_type")]
    pub media_type: String,
    #[serde(default)]
    pub index: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_id: Option<String>,
}

fn default_media_type() -> String {
    "photo".to_owned()
}

fn is_allowed_media_url(url: &str) -> bool {
    url.starts_with("https://pbs.twimg.com/") || url.starts_with("https://video.twimg.com/")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BrowserDiscoveredCandidate {
    pub tweet_id: String,
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default = "default_tweet_type")]
    pub tweet_type: String,
    #[serde(default)]
    pub is_repost: bool,
    #[serde(default)]
    pub has_media: bool,
    #[serde(default)]
    pub media_count: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quoted_tweet: Option<BrowserTweet>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_kind: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub media_urls: Vec<BrowserDiscoveredMedia>,
}

fn default_tweet_type() -> String {
    "post".to_owned()
}

fn validate_quoted_tweet(tweet: &BrowserTweet) -> Result<(), ProtocolError> {
    if tweet.tweet_id.is_empty() || !tweet.tweet_id.chars().all(|c| c.is_ascii_digit()) {
        return Err(ProtocolError::InvalidTweetId);
    }
    if extract_tweet_id(&tweet.url) != Some(tweet.tweet_id.as_str()) {
        return Err(ProtocolError::InvalidTweetUrl);
    }
    if !matches!(
        tweet.tweet_type.as_str(),
        "post" | "reply" | "quote" | "retweet"
    ) {
        return Err(ProtocolError::InvalidTweetType);
    }
    if let Some(quoted) = &tweet.quoted_tweet {
        validate_quoted_tweet(quoted)?;
    }
    Ok(())
}

impl BrowserRequest {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        let (protocol_version, request_id) = match self {
            Self::ArchiveRequest {
                protocol_version,
                request_id,
                tweet,
            } => {
                if tweet.tweet_id.is_empty() || !tweet.tweet_id.chars().all(|c| c.is_ascii_digit())
                {
                    return Err(ProtocolError::InvalidTweetId);
                }
                if extract_tweet_id(&tweet.url) != Some(tweet.tweet_id.as_str()) {
                    return Err(ProtocolError::InvalidTweetUrl);
                }
                if !matches!(
                    tweet.tweet_type.as_str(),
                    "post" | "reply" | "quote" | "retweet"
                ) {
                    return Err(ProtocolError::InvalidTweetType);
                }
                if let Some(quoted) = &tweet.quoted_tweet {
                    validate_quoted_tweet(quoted)?;
                }
                (protocol_version, request_id)
            }
            Self::QueryStatus {
                protocol_version,
                request_id,
                tweet_ids,
            } => {
                if tweet_ids.is_empty()
                    || tweet_ids.len() > 100
                    || tweet_ids
                        .iter()
                        .any(|id| id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()))
                {
                    return Err(ProtocolError::InvalidTweetId);
                }
                (protocol_version, request_id)
            }
            Self::AccountBatchRequest {
                protocol_version,
                request_id,
                username,
                profile_url,
                cookies_txt,
                since: _,
                limit: _,
                include_reposts: _,
                media_kind: _,
            } => {
                let normalized = username.trim().trim_start_matches('@');
                if !is_valid_x_handle(normalized) && !is_virtual_bookmarks_handle(normalized) {
                    return Err(ProtocolError::InvalidTweetUrl);
                }
                let Some(extracted) = extract_account_username(profile_url) else {
                    return Err(ProtocolError::InvalidTweetUrl);
                };
                if !extracted.eq_ignore_ascii_case(normalized) {
                    return Err(ProtocolError::InvalidTweetUrl);
                }
                if cookies_txt
                    .as_ref()
                    .is_some_and(|raw| raw.len() > 1_048_576)
                {
                    return Err(ProtocolError::InvalidRequestId);
                }
                (protocol_version, request_id)
            }
            Self::CookiesSnapshot {
                protocol_version,
                request_id,
                cookies_txt,
            } => {
                if cookies_txt
                    .as_ref()
                    .is_some_and(|raw| raw.len() > 1_048_576)
                {
                    return Err(ProtocolError::InvalidRequestId);
                }
                (protocol_version, request_id)
            }
            Self::AccountBatchDiscoveryChunk {
                protocol_version,
                request_id,
                batch_id,
                candidates,
                has_more: _,
            } => {
                if batch_id.is_empty() || batch_id.len() > 128 || candidates.len() > 50 {
                    return Err(ProtocolError::InvalidRequestId);
                }
                for candidate in candidates {
                    if candidate.tweet_id.is_empty()
                        || !candidate.tweet_id.chars().all(|c| c.is_ascii_digit())
                    {
                        return Err(ProtocolError::InvalidTweetId);
                    }
                    if extract_tweet_id(&candidate.url) != Some(candidate.tweet_id.as_str()) {
                        return Err(ProtocolError::InvalidTweetUrl);
                    }
                    if !matches!(
                        candidate.tweet_type.as_str(),
                        "post" | "reply" | "quote" | "retweet"
                    ) {
                        return Err(ProtocolError::InvalidTweetType);
                    }
                    if candidate.media_urls.len() > 16 {
                        return Err(ProtocolError::InvalidRequestId);
                    }
                    for media in &candidate.media_urls {
                        if !is_allowed_media_url(&media.url)
                            || !matches!(
                                media.media_type.as_str(),
                                "photo" | "video" | "animated_gif"
                            )
                        {
                            return Err(ProtocolError::InvalidTweetUrl);
                        }
                    }
                }
                (protocol_version, request_id)
            }
            Self::AccountBatchDiscoveryComplete {
                protocol_version,
                request_id,
                batch_id,
                total_discovered: _,
                stopped_reason,
            } => {
                if batch_id.is_empty()
                    || batch_id.len() > 128
                    || !matches!(
                        stopped_reason.as_str(),
                        "completed" | "since_reached" | "limit_reached" | "user_stopped"
                    )
                {
                    return Err(ProtocolError::InvalidRequestId);
                }
                (protocol_version, request_id)
            }
            Self::AccountBatchDiscoveryFailed {
                protocol_version,
                request_id,
                batch_id,
                error_code,
                error_message,
            } => {
                if batch_id.is_empty()
                    || batch_id.len() > 128
                    || error_code.is_empty()
                    || error_code.len() > 64
                    || !error_code
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_')
                    || error_message.len() > 512
                {
                    return Err(ProtocolError::InvalidRequestId);
                }
                (protocol_version, request_id)
            }
            Self::QueryAccountSummary {
                protocol_version,
                request_id,
                username,
            } => {
                let normalized = username.trim().trim_start_matches('@');
                if !is_valid_x_handle(normalized) {
                    return Err(ProtocolError::InvalidTweetUrl);
                }
                (protocol_version, request_id)
            }
            Self::ListCommonTags {
                protocol_version,
                request_id,
                limit,
            } => {
                if limit.is_some_and(|n| n == 0 || n > 200) {
                    return Err(ProtocolError::InvalidRequestId);
                }
                (protocol_version, request_id)
            }
        };
        if *protocol_version != PROTOCOL_VERSION {
            return Err(ProtocolError::UnsupportedVersion(*protocol_version));
        }
        if request_id.is_empty() || request_id.len() > 128 {
            return Err(ProtocolError::InvalidRequestId);
        }
        Ok(())
    }
}

/// Extract the status id from one supported canonical X URL shape.
pub fn extract_tweet_id(url: &str) -> Option<&str> {
    let (scheme, remainder) = url.split_once("://")?;
    if scheme != "https" {
        return None;
    }
    let (authority, path) = remainder.split_once('/')?;
    if authority != "x.com" && authority != "twitter.com" {
        return None;
    }
    if path.contains('?') || path.contains('#') {
        return None;
    }
    let segments: Vec<&str> = path.split('/').collect();
    if segments.len() != 3
        || segments[0].is_empty()
        || (segments[1] != "status" && segments[1] != "statuses")
        || segments[2].is_empty()
        || !segments[2].bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    Some(segments[2])
}

const RESERVED_X_HANDLES: [&str; 14] = [
    "home",
    "explore",
    "notifications",
    "messages",
    "settings",
    "search",
    "i",
    "compose",
    "login",
    "signup",
    "tos",
    "privacy",
    "intent",
    "hashtag",
];

fn is_valid_x_handle(handle: &str) -> bool {
    !handle.is_empty()
        && handle.len() <= 15
        && handle
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        && !RESERVED_X_HANDLES
            .iter()
            .any(|reserved| handle.eq_ignore_ascii_case(reserved))
}

/// Virtual handle used to represent the authenticated user's X Bookmarks feed.
pub const VIRTUAL_BOOKMARKS_HANDLE: &str = "bookmarks";
/// Virtual handle used to represent the authenticated user's X Likes feed.
pub const VIRTUAL_LIKES_HANDLE: &str = "likes";

/// Return true when `handle` is the virtual `@bookmarks` batch source.
pub fn is_virtual_bookmarks_handle(handle: &str) -> bool {
    handle.eq_ignore_ascii_case(VIRTUAL_BOOKMARKS_HANDLE)
}

/// Return true when `handle` is the virtual `@likes` batch source.
pub fn is_virtual_likes_handle(handle: &str) -> bool {
    handle.eq_ignore_ascii_case(VIRTUAL_LIKES_HANDLE)
}

/// Return true when `handle` is any virtual multi-author batch source (`@bookmarks` or `@likes`).
pub fn is_virtual_batch_handle(handle: &str) -> bool {
    is_virtual_bookmarks_handle(handle) || is_virtual_likes_handle(handle)
}

/// Extract the account handle from one canonical X profile URL (`https://x.com/<handle>`),
/// the canonical X bookmarks URL (`https://x.com/i/bookmarks`), or a likes URL
/// (`https://x.com/<handle>/likes` / `https://x.com/i/likes`).
pub fn extract_account_username(url: &str) -> Option<&str> {
    let (scheme, remainder) = url.split_once("://")?;
    if scheme != "https" {
        return None;
    }
    let (authority, path) = remainder.split_once('/')?;
    if authority != "x.com" && authority != "twitter.com" {
        return None;
    }
    if path.contains('?') || path.contains('#') {
        return None;
    }
    let trimmed = path.trim_end_matches('/');
    if trimmed.eq_ignore_ascii_case("i/bookmarks") {
        return Some(VIRTUAL_BOOKMARKS_HANDLE);
    }
    if trimmed.eq_ignore_ascii_case("i/likes") {
        return Some(VIRTUAL_LIKES_HANDLE);
    }
    if let Some((owner, sub)) = trimmed.split_once('/') {
        if sub.eq_ignore_ascii_case("likes") && is_valid_x_handle(owner) {
            return Some(VIRTUAL_LIKES_HANDLE);
        }
        return None;
    }
    if !is_valid_x_handle(trimmed) {
        return None;
    }
    Some(trimmed)
}
