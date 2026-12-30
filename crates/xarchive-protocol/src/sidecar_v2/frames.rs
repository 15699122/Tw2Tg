use crate::{ProtocolError, SIDECAR_PROTOCOL_VERSION, extract_tweet_id};

use super::types::{
    DiscoveryCandidate, DiscoveryStats, DownloadResult, ExtractionResult, MAX_KNOWN_TWEET_IDS,
    SidecarV2Capability, SidecarV2Command, SidecarV2CommandType, SidecarV2Error, SidecarV2Event,
    SidecarV2EventType,
};
use super::validation::{
    has_required_capabilities, is_profile_url, reject_success_error_fields, validate_job_id,
    validate_protocol_version, validate_request_id,
};

impl SidecarV2Command {
    pub fn hello(request_id: impl Into<String>) -> Self {
        Self {
            protocol_version: SIDECAR_PROTOCOL_VERSION,
            request_id: request_id.into(),
            cmd: SidecarV2CommandType::Hello,
            job_id: "system".to_owned(),
            url: None,
            browser: None,
            profile: None,
            cookies_file: None,
            staging_dir: None,
            user_args: Vec::new(),
            stop_after_tweet_id: None,
            stop_before_created_at: None,
            known_tweet_ids: Vec::new(),
            consecutive_known_stop: None,
            max_candidates: None,
            max_new_candidates: None,
        }
    }

    pub fn cancel(request_id: impl Into<String>, job_id: impl Into<String>) -> Self {
        Self {
            protocol_version: SIDECAR_PROTOCOL_VERSION,
            request_id: request_id.into(),
            cmd: SidecarV2CommandType::Cancel,
            job_id: job_id.into(),
            url: None,
            browser: None,
            profile: None,
            cookies_file: None,
            staging_dir: None,
            user_args: Vec::new(),
            stop_after_tweet_id: None,
            stop_before_created_at: None,
            known_tweet_ids: Vec::new(),
            consecutive_known_stop: None,
            max_candidates: None,
            max_new_candidates: None,
        }
    }

    pub fn shutdown(request_id: impl Into<String>) -> Self {
        Self {
            protocol_version: SIDECAR_PROTOCOL_VERSION,
            request_id: request_id.into(),
            cmd: SidecarV2CommandType::Shutdown,
            job_id: "system".to_owned(),
            url: None,
            browser: None,
            profile: None,
            cookies_file: None,
            staging_dir: None,
            user_args: Vec::new(),
            stop_after_tweet_id: None,
            stop_before_created_at: None,
            known_tweet_ids: Vec::new(),
            consecutive_known_stop: None,
            max_candidates: None,
            max_new_candidates: None,
        }
    }

    pub fn extract(
        request_id: impl Into<String>,
        job_id: impl Into<String>,
        url: impl Into<String>,
        browser: Option<String>,
        profile: Option<String>,
    ) -> Self {
        Self {
            protocol_version: SIDECAR_PROTOCOL_VERSION,
            request_id: request_id.into(),
            cmd: SidecarV2CommandType::Extract,
            job_id: job_id.into(),
            url: Some(url.into()),
            browser,
            profile,
            cookies_file: None,
            staging_dir: None,
            user_args: Vec::new(),
            stop_after_tweet_id: None,
            stop_before_created_at: None,
            known_tweet_ids: Vec::new(),
            consecutive_known_stop: None,
            max_candidates: None,
            max_new_candidates: None,
        }
    }

    pub fn download(
        request_id: impl Into<String>,
        job_id: impl Into<String>,
        url: impl Into<String>,
        browser: Option<String>,
        profile: Option<String>,
        staging_dir: impl Into<String>,
        user_args: Vec<String>,
    ) -> Self {
        Self {
            protocol_version: SIDECAR_PROTOCOL_VERSION,
            request_id: request_id.into(),
            cmd: SidecarV2CommandType::Download,
            job_id: job_id.into(),
            url: Some(url.into()),
            browser,
            profile,
            cookies_file: None,
            staging_dir: Some(staging_dir.into()),
            user_args,
            stop_after_tweet_id: None,
            stop_before_created_at: None,
            known_tweet_ids: Vec::new(),
            consecutive_known_stop: None,
            max_candidates: None,
            max_new_candidates: None,
        }
    }

    pub fn discover(
        request_id: impl Into<String>,
        job_id: impl Into<String>,
        profile_url: impl Into<String>,
        browser: Option<String>,
        profile: Option<String>,
    ) -> Self {
        Self {
            protocol_version: SIDECAR_PROTOCOL_VERSION,
            request_id: request_id.into(),
            cmd: SidecarV2CommandType::Discover,
            job_id: job_id.into(),
            url: Some(profile_url.into()),
            browser,
            profile,
            cookies_file: None,
            staging_dir: None,
            user_args: Vec::new(),
            stop_after_tweet_id: None,
            stop_before_created_at: None,
            known_tweet_ids: Vec::new(),
            consecutive_known_stop: None,
            max_candidates: None,
            max_new_candidates: None,
        }
    }

    pub fn with_cookies_file(mut self, cookies_file: Option<String>) -> Self {
        self.cookies_file = cookies_file;
        self
    }

    pub fn with_early_stop(
        mut self,
        stop_after_tweet_id: Option<String>,
        stop_before_created_at: Option<String>,
        known_tweet_ids: Vec<String>,
        consecutive_known_stop: Option<u32>,
        max_candidates: Option<u32>,
    ) -> Self {
        self.stop_after_tweet_id = stop_after_tweet_id;
        self.stop_before_created_at = stop_before_created_at;
        self.known_tweet_ids = known_tweet_ids;
        self.consecutive_known_stop = consecutive_known_stop;
        self.max_candidates = max_candidates;
        self
    }

    pub fn with_max_new_candidates(mut self, max_new_candidates: Option<u32>) -> Self {
        self.max_new_candidates = max_new_candidates;
        self
    }

    fn has_early_stop_fields(&self) -> bool {
        self.stop_after_tweet_id.is_some()
            || self.stop_before_created_at.is_some()
            || !self.known_tweet_ids.is_empty()
            || self.consecutive_known_stop.is_some()
            || self.max_candidates.is_some()
            || self.max_new_candidates.is_some()
    }

    /// Validate framing plus command-specific identity rules.
    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_protocol_version(self.protocol_version)?;
        validate_request_id(&self.request_id)?;
        validate_job_id(&self.job_id)?;

        if self.cmd != SidecarV2CommandType::Discover && self.has_early_stop_fields() {
            return Err(ProtocolError::InvalidSidecarV2Command);
        }

        match self.cmd {
            SidecarV2CommandType::Hello | SidecarV2CommandType::Shutdown => {
                if self.url.is_some()
                    || self.cookies_file.is_some()
                    || self.staging_dir.is_some()
                    || !self.user_args.is_empty()
                {
                    return Err(ProtocolError::InvalidSidecarV2Command);
                }
            }
            SidecarV2CommandType::Extract => {
                let url = self.url.as_deref().ok_or(ProtocolError::InvalidTweetUrl)?;
                extract_tweet_id(url).ok_or(ProtocolError::InvalidTweetUrl)?;
                if self.job_id == "system" {
                    return Err(ProtocolError::InvalidSidecarV2Identity);
                }
                if self.staging_dir.is_some() || !self.user_args.is_empty() {
                    return Err(ProtocolError::InvalidSidecarV2Command);
                }
            }
            SidecarV2CommandType::Download => {
                let url = self.url.as_deref().ok_or(ProtocolError::InvalidTweetUrl)?;
                extract_tweet_id(url).ok_or(ProtocolError::InvalidTweetUrl)?;
                if self.job_id == "system" {
                    return Err(ProtocolError::InvalidSidecarV2Identity);
                }
                // The worker writes bytes directly, so the command must name
                // the absolute staging directory both sides agree on.
                let staging = self
                    .staging_dir
                    .as_deref()
                    .ok_or(ProtocolError::InvalidSidecarV2Command)?;
                let staging_path = std::path::Path::new(staging);
                if staging.is_empty()
                    || staging.len() > 4096
                    || !staging_path.is_absolute()
                    || staging.contains('\0')
                {
                    return Err(ProtocolError::InvalidSidecarV2Command);
                }
                if self.user_args.len() > 128
                    || self.user_args.iter().any(|arg| {
                        arg.is_empty()
                            || arg.len() > 4096
                            || arg.contains('\0')
                            || arg.contains(['\n', '\r'])
                    })
                {
                    return Err(ProtocolError::InvalidSidecarV2Command);
                }
            }
            SidecarV2CommandType::Discover => {
                let profile_url = self.url.as_deref().ok_or(ProtocolError::InvalidTweetUrl)?;
                if !is_profile_url(profile_url) {
                    return Err(ProtocolError::InvalidTweetUrl);
                }
                if self.job_id == "system" {
                    return Err(ProtocolError::InvalidSidecarV2Identity);
                }
                if self.staging_dir.is_some() || !self.user_args.is_empty() {
                    return Err(ProtocolError::InvalidSidecarV2Command);
                }
                if let Some(stop_id) = &self.stop_after_tweet_id
                    && (stop_id.is_empty()
                        || stop_id.len() > 32
                        || !stop_id.bytes().all(|b| b.is_ascii_digit()))
                {
                    return Err(ProtocolError::InvalidSidecarV2Command);
                }
                if let Some(cutoff) = &self.stop_before_created_at
                    && (cutoff.is_empty()
                        || cutoff.len() > 64
                        || cutoff.chars().any(char::is_control))
                {
                    return Err(ProtocolError::InvalidSidecarV2Command);
                }
                if self.known_tweet_ids.len() > MAX_KNOWN_TWEET_IDS
                    || self.known_tweet_ids.iter().any(|id| {
                        id.is_empty() || id.len() > 32 || !id.bytes().all(|b| b.is_ascii_digit())
                    })
                {
                    return Err(ProtocolError::InvalidSidecarV2Command);
                }
                if let Some(threshold) = self.consecutive_known_stop
                    && !(1..=100).contains(&threshold)
                {
                    return Err(ProtocolError::InvalidSidecarV2Command);
                }
                if let Some(max_candidates) = self.max_candidates
                    && !(1..=10_000).contains(&max_candidates)
                {
                    return Err(ProtocolError::InvalidSidecarV2Command);
                }
                if let Some(max_new_candidates) = self.max_new_candidates
                    && !(1..=10_000).contains(&max_new_candidates)
                {
                    return Err(ProtocolError::InvalidSidecarV2Command);
                }
            }
            SidecarV2CommandType::Cancel => {
                if self.job_id.is_empty() || self.job_id.len() > 128 {
                    return Err(ProtocolError::InvalidSidecarV2Identity);
                }
                if self.staging_dir.is_some() || !self.user_args.is_empty() {
                    return Err(ProtocolError::InvalidSidecarV2Command);
                }
            }
        }

        if let Some(browser) = &self.browser
            && (browser.is_empty() || browser.len() > 64)
        {
            return Err(ProtocolError::InvalidSidecarV2Command);
        }
        if let Some(profile) = &self.profile
            && (profile.is_empty() || profile.len() > 128)
        {
            return Err(ProtocolError::InvalidSidecarV2Command);
        }
        Ok(())
    }
}

impl SidecarV2Event {
    pub fn ready(
        job_id: impl Into<String>,
        request_id: Option<String>,
        capabilities: Vec<SidecarV2Capability>,
    ) -> Self {
        Self {
            protocol_version: SIDECAR_PROTOCOL_VERSION,
            event: SidecarV2EventType::Ready,
            job_id: job_id.into(),
            request_id,
            capabilities: Some(capabilities),
            result: None,
            download: None,
            candidate: None,
            candidates_found: None,
            discovery_stats: None,
            error_code: None,
            error_message: None,
            level: None,
            message: None,
        }
    }

    pub fn extraction_started(job_id: impl Into<String>, request_id: Option<String>) -> Self {
        Self {
            protocol_version: SIDECAR_PROTOCOL_VERSION,
            event: SidecarV2EventType::ExtractionStarted,
            job_id: job_id.into(),
            request_id,
            capabilities: None,
            result: None,
            download: None,
            candidate: None,
            candidates_found: None,
            discovery_stats: None,
            error_code: None,
            error_message: None,
            level: None,
            message: None,
        }
    }

    pub fn discovery_started(job_id: impl Into<String>, request_id: Option<String>) -> Self {
        Self {
            protocol_version: SIDECAR_PROTOCOL_VERSION,
            event: SidecarV2EventType::DiscoveryStarted,
            job_id: job_id.into(),
            request_id,
            capabilities: None,
            result: None,
            download: None,
            candidate: None,
            candidates_found: None,
            discovery_stats: None,
            error_code: None,
            error_message: None,
            level: None,
            message: None,
        }
    }

    pub fn candidate(
        job_id: impl Into<String>,
        request_id: Option<String>,
        candidate: DiscoveryCandidate,
    ) -> Self {
        Self {
            protocol_version: SIDECAR_PROTOCOL_VERSION,
            event: SidecarV2EventType::Candidate,
            job_id: job_id.into(),
            request_id,
            capabilities: None,
            result: None,
            download: None,
            candidate: Some(candidate),
            candidates_found: None,
            discovery_stats: None,
            error_code: None,
            error_message: None,
            level: None,
            message: None,
        }
    }

    pub fn discovery_completed(
        job_id: impl Into<String>,
        request_id: Option<String>,
        candidates_found: u64,
    ) -> Self {
        Self {
            protocol_version: SIDECAR_PROTOCOL_VERSION,
            event: SidecarV2EventType::DiscoveryCompleted,
            job_id: job_id.into(),
            request_id,
            capabilities: None,
            result: None,
            download: None,
            candidate: None,
            candidates_found: Some(candidates_found),
            discovery_stats: None,
            error_code: None,
            error_message: None,
            level: None,
            message: None,
        }
    }

    pub fn with_discovery_stats(mut self, stats: DiscoveryStats) -> Self {
        self.discovery_stats = Some(stats);
        self
    }

    pub fn extracted(
        job_id: impl Into<String>,
        request_id: Option<String>,
        result: ExtractionResult,
    ) -> Self {
        Self {
            protocol_version: SIDECAR_PROTOCOL_VERSION,
            event: SidecarV2EventType::Extracted,
            job_id: job_id.into(),
            request_id,
            capabilities: None,
            result: Some(result),
            download: None,
            candidate: None,
            candidates_found: None,
            discovery_stats: None,
            error_code: None,
            error_message: None,
            level: None,
            message: None,
        }
    }

    pub fn download_started(job_id: impl Into<String>, request_id: Option<String>) -> Self {
        Self {
            protocol_version: SIDECAR_PROTOCOL_VERSION,
            event: SidecarV2EventType::DownloadStarted,
            job_id: job_id.into(),
            request_id,
            capabilities: None,
            result: None,
            download: None,
            candidate: None,
            candidates_found: None,
            discovery_stats: None,
            error_code: None,
            error_message: None,
            level: None,
            message: None,
        }
    }

    pub fn download_completed(
        job_id: impl Into<String>,
        request_id: Option<String>,
        download: DownloadResult,
        result: Option<ExtractionResult>,
    ) -> Self {
        Self {
            protocol_version: SIDECAR_PROTOCOL_VERSION,
            event: SidecarV2EventType::DownloadCompleted,
            job_id: job_id.into(),
            request_id,
            capabilities: None,
            result,
            download: Some(download),
            candidate: None,
            candidates_found: None,
            discovery_stats: None,
            error_code: None,
            error_message: None,
            level: None,
            message: None,
        }
    }

    pub fn failed(
        job_id: impl Into<String>,
        request_id: Option<String>,
        error: SidecarV2Error,
    ) -> Self {
        Self {
            protocol_version: SIDECAR_PROTOCOL_VERSION,
            event: SidecarV2EventType::Failed,
            job_id: job_id.into(),
            request_id,
            capabilities: None,
            result: None,
            download: None,
            candidate: None,
            candidates_found: None,
            discovery_stats: None,
            error_code: Some(error.error_code),
            error_message: Some(error.error_message),
            level: None,
            message: None,
        }
    }

    /// Validate framing plus event-specific payload rules.
    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_protocol_version(self.protocol_version)?;
        if let Some(request_id) = &self.request_id {
            validate_request_id(request_id)?;
        }
        validate_job_id(&self.job_id)?;
        // New discovery fields must not ride on unrelated event types.
        if self.event != SidecarV2EventType::Candidate && self.candidate.is_some() {
            return Err(ProtocolError::InvalidSidecarV2Event);
        }
        if self.event != SidecarV2EventType::DiscoveryCompleted
            && (self.candidates_found.is_some() || self.discovery_stats.is_some())
        {
            return Err(ProtocolError::InvalidSidecarV2Event);
        }
        if self.event != SidecarV2EventType::DownloadCompleted && self.download.is_some() {
            return Err(ProtocolError::InvalidSidecarV2Event);
        }

        match self.event {
            SidecarV2EventType::Ready => {
                let capabilities = self
                    .capabilities
                    .as_deref()
                    .ok_or(ProtocolError::InvalidSidecarV2Capability)?;
                if !has_required_capabilities(capabilities) {
                    return Err(ProtocolError::InvalidSidecarV2Capability);
                }
                reject_success_error_fields(self)?;
            }
            SidecarV2EventType::ExtractionStarted
            | SidecarV2EventType::DiscoveryStarted
            | SidecarV2EventType::Cancelled
            | SidecarV2EventType::Log => {
                if self.result.is_some() || self.capabilities.is_some() {
                    return Err(ProtocolError::InvalidSidecarV2Event);
                }
                if self.event == SidecarV2EventType::Log {
                    match self.message.as_deref() {
                        Some(message) if !message.is_empty() && message.len() <= 4000 => {}
                        _ => return Err(ProtocolError::InvalidSidecarV2Event),
                    }
                    if let Some(level) = &self.level
                        && !matches!(level.as_str(), "debug" | "info" | "warning" | "error")
                    {
                        return Err(ProtocolError::InvalidSidecarV2Event);
                    }
                } else {
                    reject_success_error_fields(self)?;
                }
            }
            SidecarV2EventType::Extracted => {
                let result = self
                    .result
                    .as_ref()
                    .ok_or(ProtocolError::InvalidSidecarV2Event)?;
                result.validate()?;
                reject_success_error_fields(self)?;
            }
            SidecarV2EventType::DownloadStarted => {
                if self.result.is_some() || self.capabilities.is_some() || self.download.is_some() {
                    return Err(ProtocolError::InvalidSidecarV2Event);
                }
                reject_success_error_fields(self)?;
            }
            SidecarV2EventType::DownloadCompleted => {
                let download = self
                    .download
                    .as_ref()
                    .ok_or(ProtocolError::InvalidSidecarV2Event)?;
                download.validate()?;
                if let Some(result) = self.result.as_ref() {
                    result.validate()?;
                }
                reject_success_error_fields(self)?;
            }
            SidecarV2EventType::Candidate => {
                let candidate = self
                    .candidate
                    .as_ref()
                    .ok_or(ProtocolError::InvalidSidecarV2Event)?;
                candidate.validate()?;
                if self.result.is_some() || self.capabilities.is_some() {
                    return Err(ProtocolError::InvalidSidecarV2Event);
                }
                reject_success_error_fields(self)?;
            }
            SidecarV2EventType::DiscoveryCompleted => {
                match self.candidates_found {
                    Some(count) if count <= 1_000_000 => {}
                    _ => return Err(ProtocolError::InvalidSidecarV2Event),
                }
                if let Some(stats) = self.discovery_stats.as_ref()
                    && !matches!(
                        stats.stop_reason.as_str(),
                        "COMPLETED"
                            | "SOURCE_EXHAUSTED"
                            | "EMPTY_SOURCE"
                            | "KNOWN_BOUNDARY"
                            | "MAX_CANDIDATES"
                            | "MAX_NEW_CANDIDATES"
                            | "AUTH_REQUIRED"
                            | "RATE_LIMITED"
                            | "EXTRACTOR_NO_OUTPUT"
                            | "PARSE_FAILED"
                    )
                {
                    return Err(ProtocolError::InvalidSidecarV2Event);
                }
                if self.result.is_some() || self.capabilities.is_some() {
                    return Err(ProtocolError::InvalidSidecarV2Event);
                }
                reject_success_error_fields(self)?;
            }
            SidecarV2EventType::Failed => {
                if self.result.is_some() || self.capabilities.is_some() {
                    return Err(ProtocolError::InvalidSidecarV2Event);
                }
                match (&self.error_code, &self.error_message) {
                    (Some(code), Some(message))
                        if !code.trim().is_empty()
                            && code.len() <= 64
                            && !message.trim().is_empty()
                            && message.len() <= 500 => {}
                    _ => return Err(ProtocolError::InvalidSidecarV2Event),
                }
            }
        }
        Ok(())
    }
}
