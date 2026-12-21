use std::sync::{Arc, Mutex};

use crate::contract::{BotToken, TelegramError, TelegramResponse};
use crate::formatting::MediaKind;
use crate::retry_policy::RequestProgress;
use crate::transport::ReqwestTelegramTransport;
use crate::{
    CancellationToken, SendAttemptError, SendAttemptSuccess, TELEGRAM_ALBUM_MIN_ITEMS,
    TELEGRAM_MEDIA_GROUP_LIMIT,
};

use super::multipart::{
    build_file_part, map_upload_send_error, open_and_verify_upload_file,
    read_bounded_upload_response,
};
use super::progress::{
    AlbumProgress, UploadProgressCallback, album_watchdog, emit_upload_progress,
    progress_from_phase,
};
use super::types::{UploadRequest, UploadStage, UploadTimeouts, validate_upload_request};

/// One item of an album body: either a file to stream, or an already cached
/// `file_id` Telegram can reuse for this bot (plan TG-05).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AlbumItemUpload {
    File(Box<UploadRequest>),
    CachedFileId {
        media_kind: MediaKind,
        file_id: String,
        caption: Option<String>,
    },
}

/// Streams a whole album (`sendMediaGroup`) as `multipart/form-data`.
///
/// Every file part is length-known and pull-based, so an album of videos is
/// never buffered whole. An item whose `file_id` is already cached for this
/// bot is sent as that value instead of being uploaded again.
#[allow(clippy::too_many_arguments)]
pub async fn send_media_group_attempt<P>(
    transport: &ReqwestTelegramTransport,
    token: &BotToken,
    chat_id: &str,
    message_thread_id: Option<i64>,
    items: &[AlbumItemUpload],
    timeouts: &UploadTimeouts,
    cancellation: &CancellationToken,
    on_progress: P,
) -> Result<SendAttemptSuccess, SendAttemptError>
where
    P: FnMut(UploadStage) + Send + 'static,
{
    if chat_id.trim().is_empty() {
        return Err(SendAttemptError::new(
            TelegramError::InvalidChatId,
            RequestProgress::NotSent,
        ));
    }
    if !(TELEGRAM_ALBUM_MIN_ITEMS..=TELEGRAM_MEDIA_GROUP_LIMIT).contains(&items.len()) {
        // One item is a single-media send, and more than the limit is refused
        // before any request is built.
        return Err(SendAttemptError::new(
            TelegramError::InvalidUploadRequest(format!(
                "an album needs {TELEGRAM_ALBUM_MIN_ITEMS}..={TELEGRAM_MEDIA_GROUP_LIMIT} items, got {}",
                items.len()
            )),
            RequestProgress::NotSent,
        ));
    }
    let progress: Arc<Mutex<UploadProgressCallback>> = Arc::new(Mutex::new(Box::new({
        let mut moved = on_progress;
        move |stage: UploadStage| moved(stage)
    })));
    emit_upload_progress(&progress, UploadStage::Queued);
    emit_upload_progress(&progress, UploadStage::CheckingFile);

    // Prepare every file before anything reaches the wire: an album must never
    // be half-sent because a later file turned out to be unreadable.
    let mut prepared: Vec<Option<(tokio::fs::File, UploadRequest, u64)>> =
        Vec::with_capacity(items.len());
    let mut total_bytes = 0_u64;
    for item in items {
        match item {
            AlbumItemUpload::CachedFileId { file_id, .. } => {
                if file_id.trim().is_empty() {
                    return Err(SendAttemptError::new(
                        TelegramError::InvalidUploadRequest(
                            "cached file id must not be empty".to_owned(),
                        ),
                        RequestProgress::NotSent,
                    ));
                }
                prepared.push(None);
            }
            AlbumItemUpload::File(request) => {
                validate_upload_request(request)
                    .map_err(|error| SendAttemptError::new(error, RequestProgress::NotSent))?;
                let (file, size) = open_and_verify_upload_file(transport, request)
                    .await
                    .map_err(|error| SendAttemptError::new(error, RequestProgress::NotSent))?;
                total_bytes = total_bytes.saturating_add(size);
                prepared.push(Some((file, (**request).clone(), size)));
            }
        }
    }

    let album_progress = Arc::new(AlbumProgress::new(items.len() as u64, total_bytes));
    let mut media = Vec::with_capacity(items.len());
    let mut form = reqwest::multipart::Form::new().text("chat_id", chat_id.to_owned());
    for (index, (item, entry)) in items.iter().zip(prepared.iter()).enumerate() {
        match (item, entry) {
            (
                AlbumItemUpload::CachedFileId {
                    media_kind,
                    file_id,
                    caption,
                },
                _,
            ) => {
                let mut media_item = serde_json::json!({
                    "type": media_kind.api_media_type(),
                    "media": file_id,
                });
                if let Some(caption) = caption {
                    media_item["caption"] = serde_json::Value::String(caption.clone());
                }
                media.push(media_item);
            }
            (AlbumItemUpload::File(_), Some((file, request, size))) => {
                let reader = file.try_clone().await.map_err(|error| {
                    SendAttemptError::new(
                        TelegramError::FileUnreadable(format!("{}: {error}", request.file_name)),
                        RequestProgress::NotSent,
                    )
                })?;
                let part = build_file_part(
                    reader,
                    request,
                    *size,
                    album_progress.clone(),
                    Arc::clone(&progress),
                )
                .map_err(|error| SendAttemptError::new(error, RequestProgress::NotSent))?;
                let media_field = format!("media_{index}");
                let mut media_item = serde_json::json!({
                    "type": request.media_kind.api_media_type(),
                    "media": format!("attach://{media_field}"),
                });
                if let Some(caption) = request.caption.as_deref() {
                    media_item["caption"] = serde_json::Value::String(caption.to_owned());
                }
                media.push(media_item);
                form = form.part(media_field, part);
            }
            _ => {
                return Err(SendAttemptError::new(
                    TelegramError::InvalidUploadRequest("album item was not prepared".to_owned()),
                    RequestProgress::NotSent,
                ));
            }
        }
    }

    form = form.text("media", serde_json::Value::Array(media).to_string());
    if let Some(thread_id) = message_thread_id {
        form = form.text("message_thread_id", thread_id.to_string());
    }

    let client = transport
        .upload_client(timeouts)
        .map_err(|error| SendAttemptError::new(error, RequestProgress::NotSent))?;
    let url = transport.method_url(token, "sendMediaGroup");
    let upload = async {
        let response = client
            .post(url)
            .multipart(form)
            .send()
            .await
            .map_err(map_upload_send_error)?;
        let status = response.status();
        if !status.is_success() {
            return Err(TelegramError::Transport(format!(
                "HTTP status {}",
                status.as_u16()
            )));
        }
        read_bounded_upload_response(response).await
    };
    let outcome: Result<TelegramResponse, TelegramError> = tokio::select! {
        result = async {
            tokio::select! {
                result = upload => result,
                error = album_watchdog(Arc::clone(&album_progress), timeouts.clone()) => Err(error),
            }
        } => result,
        () = cancellation.cancelled() => Err(TelegramError::UploadCancelled),
    };
    // The phase is read after the send, so a failure reports what was really
    // known about the request rather than a guess.
    let phase = album_progress.phase();
    let response = match outcome {
        Ok(response) => {
            emit_upload_progress(&progress, UploadStage::AwaitingResult);
            emit_upload_progress(&progress, UploadStage::Confirmed);
            response
        }
        Err(error) => return Err(SendAttemptError::new(error, progress_from_phase(phase))),
    };

    let message_ids = response.result_message_ids();
    let telegram_message_id = message_ids.first().cloned().ok_or_else(|| {
        SendAttemptError::new(
            TelegramError::Transport(
                "Telegram confirmed the request but returned no message id".to_owned(),
            ),
            RequestProgress::Sent,
        )
    })?;
    let delivered_messages = response.result_delivered_messages();
    Ok(SendAttemptSuccess {
        telegram_message_id,
        results_json: Some(
            serde_json::json!({
                "message_ids": message_ids,
                "file_ids": response.result_file_ids(),
                "messages": delivered_messages,
            })
            .to_string(),
        ),
    })
}
