use crate::{ProtocolError, SIDECAR_PROTOCOL_VERSION, extract_tweet_id};

use super::types::{
    DiscoveryCandidate, DownloadResult, ExtractionQuotedTweet, ExtractionResult,
    MAX_TWEET_TEXT_CHARS, REQUIRED_V2_CAPABILITIES, SidecarV2Capability, SidecarV2Event,
};

impl ExtractionResult {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        if self.tweet_id.is_empty()
            || !self.tweet_id.bytes().all(|byte| byte.is_ascii_digit())
            || self.tweet_id.len() > 32
        {
            return Err(ProtocolError::InvalidTweetId);
        }
        if extract_tweet_id(&self.url) != Some(self.tweet_id.as_str()) {
            return Err(ProtocolError::InvalidSidecarV2Identity);
        }
        if !matches!(self.tweet_type.as_str(), "post" | "reply" | "quote") {
            return Err(ProtocolError::InvalidTweetType);
        }
        if let Some(text) = &self.text
            && text.chars().count() > MAX_TWEET_TEXT_CHARS
        {
            return Err(ProtocolError::InvalidSidecarV2Event);
        }
        if let Some(user_id) = &self.user_id {
            validate_numeric_id(user_id).map_err(|_| ProtocolError::InvalidSidecarV2Event)?;
        }
        if let Some(reply_to) = &self.reply_to {
            validate_numeric_id(reply_to).map_err(|_| ProtocolError::InvalidSidecarV2Event)?;
        }
        if let Some(quoted) = &self.quoted_tweet {
            validate_extraction_quoted_tweet(quoted)?;
        }
        if self.media.len() > 32 {
            return Err(ProtocolError::InvalidSidecarV2Event);
        }

        let mut expected_index = 1_u32;
        for item in &self.media {
            if item.index != expected_index {
                return Err(ProtocolError::InvalidSidecarV2Event);
            }
            expected_index = expected_index.saturating_add(1);
            if item.url.is_empty()
                || item.url.len() > 2048
                || !(item.url.starts_with("https://") || item.url.starts_with("http://"))
            {
                return Err(ProtocolError::InvalidSidecarV2Event);
            }
            if !is_safe_filename(&item.filename) {
                return Err(ProtocolError::InvalidSidecarV2Event);
            }
            if looks_like_secret_value(&item.url) {
                return Err(ProtocolError::InvalidSidecarV2Event);
            }
        }

        if self.request_headers.len() > 8 {
            return Err(ProtocolError::InvalidSidecarV2Event);
        }
        for header in &self.request_headers {
            if !is_allowlisted_header_name(&header.name) {
                return Err(ProtocolError::InvalidSidecarV2Event);
            }
            if header.value.is_empty() || header.value.len() > 2048 {
                return Err(ProtocolError::InvalidSidecarV2Event);
            }
            if looks_like_secret_value(&header.value) {
                return Err(ProtocolError::InvalidSidecarV2Event);
            }
        }
        Ok(())
    }
}

impl DownloadResult {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_numeric_id(&self.tweet_id).map_err(|_| ProtocolError::InvalidTweetId)?;
        if extract_tweet_id(&self.url) != Some(self.tweet_id.as_str()) {
            return Err(ProtocolError::InvalidSidecarV2Identity);
        }
        // A tweet without media legitimately downloads zero files; the archive
        // runner cross-checks emptiness against the extraction media list.
        if self.media.len() > 64 {
            return Err(ProtocolError::InvalidSidecarV2Event);
        }

        let mut expected_index = 1_u32;
        for file in &self.media {
            if file.index != expected_index {
                return Err(ProtocolError::InvalidSidecarV2Event);
            }
            expected_index = expected_index.saturating_add(1);
            if !is_safe_filename(&file.filename) {
                return Err(ProtocolError::InvalidSidecarV2Event);
            }
            validate_relative_media_path(&file.relative_path)?;
            if let Some(media_id) = &file.media_id
                && !is_safe_media_identity(media_id)
            {
                return Err(ProtocolError::InvalidSidecarV2Event);
            }
            if file.size_bytes == 0 || file.size_bytes > 4 * 1024 * 1024 * 1024 {
                return Err(ProtocolError::InvalidSidecarV2Event);
            }
            if let Some(mime_type) = &file.mime_type
                && (mime_type.is_empty() || mime_type.len() > 128)
            {
                return Err(ProtocolError::InvalidSidecarV2Event);
            }
        }

        if let Some(result) = &self.result {
            if result.tweet_id != self.tweet_id {
                return Err(ProtocolError::InvalidSidecarV2Identity);
            }
            result.validate()?;
        }
        Ok(())
    }
}

impl DiscoveryCandidate {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_numeric_id(&self.tweet_id)?;
        if self.url.is_empty()
            || self.url.len() > 2048
            || !(self.url.starts_with("https://") || self.url.starts_with("http://"))
        {
            return Err(ProtocolError::InvalidSidecarV2Event);
        }
        if !self.url.contains(&self.tweet_id) {
            return Err(ProtocolError::InvalidSidecarV2Identity);
        }
        if !matches!(
            self.tweet_type.as_str(),
            "post" | "reply" | "quote" | "retweet"
        ) {
            return Err(ProtocolError::InvalidTweetType);
        }
        if self.media_count > 64 {
            return Err(ProtocolError::InvalidSidecarV2Event);
        }
        if let Some(user_id) = &self.user_id {
            validate_numeric_id(user_id).map_err(|_| ProtocolError::InvalidSidecarV2Event)?;
        }
        if let Some(username) = &self.username
            && (username.is_empty() || username.len() > 64)
        {
            return Err(ProtocolError::InvalidSidecarV2Event);
        }
        Ok(())
    }
}

fn validate_extraction_quoted_tweet(quoted: &ExtractionQuotedTweet) -> Result<(), ProtocolError> {
    validate_numeric_id(&quoted.tweet_id)?;
    if quoted.url.is_empty()
        || quoted.url.len() > 2048
        || !(quoted.url.starts_with("https://") || quoted.url.starts_with("http://"))
    {
        return Err(ProtocolError::InvalidSidecarV2Event);
    }
    if !quoted.url.contains(&quoted.tweet_id) {
        return Err(ProtocolError::InvalidSidecarV2Identity);
    }
    if let Some(url_tweet_id) = extract_tweet_id(&quoted.url)
        && url_tweet_id != quoted.tweet_id
    {
        return Err(ProtocolError::InvalidSidecarV2Identity);
    }
    if let Some(user_id) = &quoted.user_id {
        validate_numeric_id(user_id).map_err(|_| ProtocolError::InvalidSidecarV2Event)?;
    }
    if let Some(text) = &quoted.text
        && text.chars().count() > MAX_TWEET_TEXT_CHARS
    {
        return Err(ProtocolError::InvalidSidecarV2Event);
    }
    if let Some(tweet_type) = &quoted.tweet_type
        && !matches!(tweet_type.as_str(), "post" | "reply" | "quote")
    {
        return Err(ProtocolError::InvalidTweetType);
    }
    Ok(())
}

fn validate_numeric_id(value: &str) -> Result<(), ProtocolError> {
    if value.is_empty() || value.len() > 32 || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(ProtocolError::InvalidTweetId);
    }
    Ok(())
}

/// Validate an account profile URL (`https://x.com/<username>`) or the
/// canonical X bookmarks URL (`https://x.com/i/bookmarks`).
pub(super) fn is_profile_url(url: &str) -> bool {
    for prefix in ["https://x.com/", "https://twitter.com/"] {
        if let Some(rest) = url.strip_prefix(prefix) {
            let rest = rest.trim_end_matches('/');
            if rest.eq_ignore_ascii_case("i/bookmarks") {
                return true;
            }
            return !rest.is_empty()
                && rest.len() <= 32
                && !rest.contains(['?', '#', '/'])
                && rest.chars().all(|character| {
                    character.is_ascii_alphanumeric() || character == '_' || character == '-'
                });
        }
    }
    false
}

pub fn has_required_capabilities(capabilities: &[SidecarV2Capability]) -> bool {
    REQUIRED_V2_CAPABILITIES
        .iter()
        .all(|required| capabilities.contains(required))
}

pub(super) fn validate_protocol_version(version: u32) -> Result<(), ProtocolError> {
    if version != SIDECAR_PROTOCOL_VERSION {
        return Err(ProtocolError::UnsupportedSidecarV2Version(version));
    }
    Ok(())
}

pub(super) fn validate_request_id(request_id: &str) -> Result<(), ProtocolError> {
    if request_id.is_empty() || request_id.len() > 128 {
        return Err(ProtocolError::InvalidRequestId);
    }
    Ok(())
}

pub(super) fn validate_job_id(job_id: &str) -> Result<(), ProtocolError> {
    if job_id.is_empty() || job_id.len() > 128 {
        return Err(ProtocolError::InvalidSidecarV2Identity);
    }
    Ok(())
}

pub(super) fn reject_success_error_fields(event: &SidecarV2Event) -> Result<(), ProtocolError> {
    if event.error_code.is_some() || event.error_message.is_some() {
        return Err(ProtocolError::InvalidSidecarV2Event);
    }
    Ok(())
}

fn is_safe_filename(filename: &str) -> bool {
    if filename.is_empty() || filename.len() > 128 {
        return false;
    }
    if filename == "." || filename == ".." {
        return false;
    }
    if filename.contains(['/', '\\', '\0']) {
        return false;
    }
    if filename.starts_with('.') {
        return false;
    }
    if filename.contains("..") {
        return false;
    }
    true
}

/// Validate a media identity token.
///
/// Media identity is not a numeric X user or tweet id: gallery-dl's stable
/// identity can be a media key or a URL file-name segment, so this only
/// enforces the same bounded, traversal-free, secret-free shape the extraction
/// media item already requires.
fn is_safe_media_identity(value: &str) -> bool {
    if value.is_empty() || value.len() > 128 || looks_like_secret_value(value) {
        return false;
    }
    !value.contains(['/', '\\', '\0'])
}

/// Validate a staging-relative media path: forward-slash separated, no
/// absolute roots, no drive letters, no parent traversal, bounded depth.
fn validate_relative_media_path(path: &str) -> Result<(), ProtocolError> {
    if path.is_empty() || path.len() > 512 {
        return Err(ProtocolError::InvalidSidecarV2Event);
    }
    if path.starts_with('/') || path.starts_with('\\') {
        return Err(ProtocolError::InvalidSidecarV2Event);
    }
    if path.contains('\\') || path.contains('\0') {
        return Err(ProtocolError::InvalidSidecarV2Event);
    }
    if path.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) && path[1..].starts_with(':') {
        return Err(ProtocolError::InvalidSidecarV2Event);
    }
    let segments = path.split('/').collect::<Vec<_>>();
    if segments.len() > 8 {
        return Err(ProtocolError::InvalidSidecarV2Event);
    }
    for segment in segments {
        if !is_safe_filename(segment) {
            return Err(ProtocolError::InvalidSidecarV2Event);
        }
    }
    Ok(())
}

fn is_allowlisted_header_name(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "referer" | "origin" | "user-agent" | "accept" | "accept-language"
    )
}

pub(super) struct Sanitizer;

impl Sanitizer {
    pub(super) fn redacted_code(code: String) -> String {
        let trimmed = code.trim();
        if trimmed.is_empty() || trimmed.len() > 64 {
            return "SIDECAR_INTERNAL_ERROR".to_owned();
        }
        if trimmed
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        {
            trimmed.to_owned()
        } else {
            "SIDECAR_INTERNAL_ERROR".to_owned()
        }
    }

    pub(super) fn bounded_message(message: String) -> String {
        let trimmed = message.trim();
        if trimmed.is_empty() {
            return "sidecar extraction failed".to_owned();
        }
        let mut bounded = trimmed.chars().take(500).collect::<String>();
        if looks_like_secret_value(&bounded) {
            bounded = "sidecar extraction failed".to_owned();
        }
        bounded
    }
}

fn looks_like_secret_value(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    for marker in ["cookie", "authorization", "bearer ", "secret", "token="] {
        if lower.contains(marker) {
            return true;
        }
    }
    false
}
