use std::path::PathBuf;
use std::time::Duration;

use crate::contract::TelegramError;
use crate::formatting::MediaKind;
use crate::transport::{validate_chat_id, validate_thread_id};

// ---------------------------------------------------------------------------
// TG-02 — localised async streaming upload transport
// ---------------------------------------------------------------------------

/// Bytes read from disk per body-stream step.
///
/// The upload body is pull-based, so at most one chunk is in flight: memory
/// does not grow with the file size and a whole video is never read at once.
pub const TELEGRAM_UPLOAD_CHUNK_BYTES: usize = 64 * 1024;

/// Layered timeouts for a streaming upload (plan TG-02).
///
/// Each layer covers a different failure mode, so a slow-but-progressing
/// transfer is not killed by the control-request timeout while a dead server
/// is still detected:
///
/// - `connect`: TCP/TLS/DNS connection setup.
/// - `body_stall`: the longest allowed gap with no bytes produced while the
///   file is streaming. Once the body has finished, this layer no longer
///   applies — a slow *server* is covered by `server_processing`.
/// - `server_processing`: the wait from the last body byte being handed over
///   until the response arrives.
/// - `total`: optional overall deadline covering the whole send.
///
/// The transport's control-request timeout (30 s) never governs large sends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadTimeouts {
    pub connect: Duration,
    pub body_stall: Duration,
    pub server_processing: Duration,
    pub total: Option<Duration>,
}

impl UploadTimeouts {
    /// Each fixed layer must be positive, so a misconfiguration fails loudly
    /// at validation time instead of firing instantly at runtime.
    pub(crate) fn validate(&self) -> Result<(), TelegramError> {
        if self.connect.is_zero() {
            return Err(TelegramError::InvalidUploadRequest(
                "connect timeout must be greater than zero".to_owned(),
            ));
        }
        if self.body_stall.is_zero() {
            return Err(TelegramError::InvalidUploadRequest(
                "body stall timeout must be greater than zero".to_owned(),
            ));
        }
        if self.server_processing.is_zero() {
            return Err(TelegramError::InvalidUploadRequest(
                "server processing timeout must be greater than zero".to_owned(),
            ));
        }
        Ok(())
    }
}

impl Default for UploadTimeouts {
    fn default() -> Self {
        Self {
            connect: Duration::from_secs(10),
            body_stall: Duration::from_secs(60),
            server_processing: Duration::from_secs(300),
            total: None,
        }
    }
}

/// One step of an upload, in emission order.
///
/// `Uploading { sent_bytes == total_bytes }` means only that the request body
/// reached the Bot API connection — it is never a "message sent" claim. Only
/// `Confirmed`, which follows a parsed `ok: true` result, means Telegram
/// accepted the message (plan TG-02 progress semantics).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UploadStage {
    Queued,
    CheckingFile,
    Uploading { sent_bytes: u64, total_bytes: u64 },
    AwaitingResult,
    Confirmed,
}

/// One media file to stream to the Bot API as `multipart/form-data`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadRequest {
    pub chat_id: String,
    pub message_thread_id: Option<i64>,
    /// Selects the method (`sendPhoto`/`sendVideo`/`sendDocument`) and the
    /// multipart field name (`photo`/`video`/`document`).
    pub media_kind: MediaKind,
    pub file_path: PathBuf,
    /// Stable display name from [`stable_upload_file_name`]; never an
    /// absolute local path.
    pub file_name: String,
    pub mime_type: Option<String>,
    pub caption: Option<String>,
    /// Re-verification hint: when present, the file size must still match at
    /// send time. Every call re-opens the file from disk, so a rebuilt
    /// request re-reads and re-verifies it (plan TG-02).
    pub expected_size: Option<u64>,
}

pub(crate) fn validate_upload_request(request: &UploadRequest) -> Result<(), TelegramError> {
    validate_chat_id(&request.chat_id)?;
    validate_thread_id(request.message_thread_id)?;
    if request.file_name.trim().is_empty() {
        return Err(TelegramError::InvalidUploadRequest(
            "file name must not be empty".to_owned(),
        ));
    }
    // The name lands verbatim in a `Content-Disposition` header: quoting,
    // CR/LF and path separators would corrupt or redirect the part.
    if request
        .file_name
        .chars()
        .any(|character| matches!(character, '"' | '\r' | '\n' | '/' | '\\'))
    {
        return Err(TelegramError::InvalidUploadRequest(
            "file name contains unsupported characters".to_owned(),
        ));
    }
    if let Some(mime_type) = request.mime_type.as_deref() {
        let trimmed = mime_type.trim();
        if trimmed.is_empty() || !trimmed.contains('/') || trimmed.contains(['\r', '\n']) {
            return Err(TelegramError::InvalidUploadRequest(
                "content type must be a single-line MIME type".to_owned(),
            ));
        }
    }
    Ok(())
}

/// Bot API method and multipart field name for a media kind.
pub(crate) fn upload_method(media_kind: MediaKind) -> (&'static str, &'static str) {
    match media_kind {
        MediaKind::Photo => ("sendPhoto", "photo"),
        MediaKind::Video => ("sendVideo", "video"),
        MediaKind::Document => ("sendDocument", "document"),
    }
}
