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
    },
    CookiesSnapshot {
        protocol_version: u32,
        request_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cookies_txt: Option<String>,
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
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BrowserArchiveStatus {
    pub tweet_id: String,
    pub job_id: Option<String>,
    pub state: String,
    pub progress: Option<serde_json::Value>,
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
            } => {
                let normalized = username.trim().trim_start_matches('@');
                if !is_valid_x_handle(normalized) {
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

/// Extract the account handle from one canonical X profile URL (`https://x.com/<handle>`).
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
    let handle = path.trim_end_matches('/');
    if handle.contains('/') || !is_valid_x_handle(handle) {
        return None;
    }
    Some(handle)
}
