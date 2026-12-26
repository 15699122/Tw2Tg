use std::sync::{Arc, Mutex};

use crate::contract::{TelegramError, TelegramResponse};
use crate::transport::{ReqwestTelegramTransport, TELEGRAM_MAX_RESPONSE_BYTES};

use super::progress::{BodyProgressSink, TrackedUploadStream, UploadProgressCallback};
use super::types::{TELEGRAM_UPLOAD_CHUNK_BYTES, UploadRequest, UploadTimeouts};

/// Re-opens and validates a local file before streaming it.
///
/// The validation order and error messages match both single-file and album
/// uploads: open, metadata, directory rejection, `max_upload_bytes` check
/// (`FileTooLarge`), and `expected_size` check (`FileChanged`).
pub(super) async fn open_and_verify_upload_file(
    transport: &ReqwestTelegramTransport,
    request: &UploadRequest,
) -> Result<(tokio::fs::File, u64), TelegramError> {
    let file = tokio::fs::File::open(&request.file_path)
        .await
        .map_err(|error| {
            TelegramError::FileUnreadable(format!("{}: {error}", request.file_name))
        })?;
    let metadata = file.metadata().await.map_err(|error| {
        TelegramError::FileUnreadable(format!("{}: {error}", request.file_name))
    })?;
    if metadata.is_dir() {
        return Err(TelegramError::FileUnreadable(format!(
            "{}: path is a directory",
            request.file_name
        )));
    }
    let total_bytes = metadata.len();
    let max_bytes = transport.max_upload_bytes();
    if total_bytes > max_bytes {
        return Err(TelegramError::FileTooLarge {
            file_name: request.file_name.clone(),
            size_bytes: total_bytes,
            max_bytes,
            endpoint_mode: transport.endpoint_mode(),
        });
    }
    if let Some(expected_size) = request.expected_size
        && expected_size != total_bytes
    {
        return Err(TelegramError::FileChanged(format!(
            "expected {expected_size} bytes, found {total_bytes}"
        )));
    }
    Ok((file, total_bytes))
}

/// Wraps an opened file in a pull-based, length-known multipart `Part`.
pub(super) fn build_file_part(
    file: tokio::fs::File,
    request: &UploadRequest,
    size: u64,
    progress_sink: Arc<dyn BodyProgressSink>,
    progress: Arc<Mutex<UploadProgressCallback>>,
) -> Result<reqwest::multipart::Part, TelegramError> {
    let body = TrackedUploadStream {
        inner: tokio_util::io::ReaderStream::with_capacity(file, TELEGRAM_UPLOAD_CHUNK_BYTES),
        progress_sink,
        progress,
        finished: false,
    };
    let mut part =
        reqwest::multipart::Part::stream_with_length(reqwest::Body::wrap_stream(body), size)
            .file_name(request.file_name.clone());
    if let Some(mime_type) = request.mime_type.as_deref() {
        part = part.mime_str(mime_type).map_err(|_| {
            TelegramError::InvalidUploadRequest("content type could not be parsed".to_owned())
        })?;
    }
    Ok(part)
}

/// Maps a `send()` failure without ever formatting the `reqwest::Error`
/// itself, because its `Display` includes the token-bearing URL.
pub(super) fn map_upload_send_error(error: reqwest::Error) -> TelegramError {
    if error.is_timeout() {
        // The upload client only configures a connect timeout, so a reqwest
        // timeout here is connection setup rather than the transfer.
        TelegramError::UploadConnectTimeout
    } else if error.is_body() {
        // The media stream failed mid-flight (file removed or truncated
        // after it was verified).
        TelegramError::FileUnreadable("media stream ended early".to_owned())
    } else {
        TelegramError::Transport("upload request failed".to_owned())
    }
}

/// Reads a Telegram response under the size bound, then parses and checks it
/// (`ok: true`, not just the HTTP status).
///
/// The Bot API returns JSON error payloads (`ok: false`, `error_code`,
/// `description`, `parameters.retry_after`) on non-2xx statuses such as 400
/// and 429, so parse the JSON body before falling back to a bare HTTP status
/// transport error.
pub(super) async fn read_bounded_upload_response(
    mut response: reqwest::Response,
) -> Result<TelegramResponse, TelegramError> {
    let status = response.status();
    if let Some(length) = response.content_length()
        && length > TELEGRAM_MAX_RESPONSE_BYTES
    {
        return Err(TelegramError::ResponseTooLarge);
    }
    let mut body: Vec<u8> = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|error| {
        if error.is_timeout() {
            TelegramError::ReadTimeout
        } else {
            TelegramError::ResponseLost
        }
    })? {
        if body.len() as u64 + chunk.len() as u64 > TELEGRAM_MAX_RESPONSE_BYTES {
            return Err(TelegramError::ResponseTooLarge);
        }
        body.extend_from_slice(&chunk);
    }
    match serde_json::from_slice::<TelegramResponse>(&body) {
        Ok(parsed) => {
            if !parsed.ok {
                return Err(TelegramError::Api {
                    code: parsed
                        .error_code
                        .unwrap_or_else(|| i64::from(status.as_u16())),
                    description: parsed
                        .description
                        .unwrap_or_else(|| "Telegram API request failed".to_owned()),
                    parameters: parsed.parameters,
                });
            }
            if !status.is_success() {
                return Err(TelegramError::Transport(format!(
                    "HTTP status {}",
                    status.as_u16()
                )));
            }
            Ok(parsed)
        }
        Err(_) if status.is_success() => Err(TelegramError::Transport(
            "invalid Telegram JSON response".to_owned(),
        )),
        Err(_) => Err(TelegramError::Transport(format!(
            "HTTP status {}",
            status.as_u16()
        ))),
    }
}

impl ReqwestTelegramTransport {
    /// The async client used for uploads. Built per upload so the layered
    /// connect timeout belongs to this send, not to the control-request
    /// client. Redirects are disabled: the URL carries the token.
    pub(super) fn upload_client(
        &self,
        timeouts: &UploadTimeouts,
    ) -> Result<reqwest::Client, TelegramError> {
        let mut builder = reqwest::Client::builder()
            .connect_timeout(timeouts.connect)
            .redirect(reqwest::redirect::Policy::none());
        if self.disable_proxy {
            builder = builder.no_proxy();
        } else if let Some(proxy) = self.proxy.as_deref() {
            let proxy = reqwest::Proxy::all(proxy).map_err(|_| {
                TelegramError::Transport("failed to apply the configured proxy".to_owned())
            })?;
            builder = builder.proxy(proxy);
        }
        builder
            .build()
            .map_err(|_| TelegramError::Transport("failed to build HTTP client".to_owned()))
    }
}
