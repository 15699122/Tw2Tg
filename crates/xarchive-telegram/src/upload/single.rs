use std::sync::{Arc, Mutex};

use crate::contract::{BotToken, TelegramError, TelegramResponse};
use crate::retry_policy::RequestProgress;
use crate::transport::ReqwestTelegramTransport;
use crate::{CancellationToken, SendAttemptError, SendAttemptSuccess};

use super::multipart::{
    build_file_part, map_upload_send_error, open_and_verify_upload_file,
    read_bounded_upload_response,
};
use super::progress::{
    UploadProgressCallback, UploadTracker, emit_upload_progress, progress_from_phase,
    upload_watchdog,
};
use super::types::{
    UploadRequest, UploadStage, UploadTimeouts, upload_method, validate_upload_request,
};

impl ReqwestTelegramTransport {
    /// Streams one media file to the Bot API over `multipart/form-data`
    /// (plan TG-02: localised async upload transport).
    ///
    /// The file is re-opened from disk, verified against `expected_size`,
    /// read in bounded chunks and handed to reqwest as a length-known part;
    /// it is never read into memory as a whole. The caller races this future
    /// against `cancellation` with `tokio::select!`; the future itself
    /// settles `UploadCancelled` when the token fires, and a request that was
    /// already sent must not be auto-retried — the caller reports `UNKNOWN`
    /// instead (plan TG-02 cancellation semantics).
    ///
    /// `on_progress` receives ordered [`UploadStage`] events. `Confirmed` is
    /// emitted only after a parsed `ok: true` result, so "uploaded" is never
    /// presented as "sent" before Telegram confirms it.
    async fn send_upload_outcome<P>(
        &self,
        token: &BotToken,
        request: &UploadRequest,
        timeouts: &UploadTimeouts,
        cancellation: &CancellationToken,
        mut on_progress: P,
    ) -> (Result<TelegramResponse, TelegramError>, RequestProgress)
    where
        P: FnMut(UploadStage) + Send + 'static,
    {
        // The tracker lives outside the send so the caller can learn what is
        // known about the request once the attempt ends.
        let tracker = Arc::new(UploadTracker::new());
        let outcome: Result<TelegramResponse, TelegramError> = async {
            on_progress(UploadStage::Queued);
            validate_upload_request(request)?;
            timeouts.validate()?;
            if cancellation.is_cancelled() {
                return Err(TelegramError::UploadCancelled);
            }

            on_progress(UploadStage::CheckingFile);
            let (file, total_bytes) = open_and_verify_upload_file(self, request).await?;

            let (method, field) = upload_method(request.media_kind);
            tracker.set_total_bytes(total_bytes);
            // The caller's callback is moved behind the shared handle the body
            // stream and the final `Confirmed` event both use.
            let progress: Arc<Mutex<UploadProgressCallback>> = Arc::new(Mutex::new(Box::new({
                let mut moved = on_progress;
                move |stage: UploadStage| moved(stage)
            })));
            let part = build_file_part(
                file,
                request,
                total_bytes,
                tracker.clone(),
                Arc::clone(&progress),
            )?;
            let mut form = reqwest::multipart::Form::new()
                .text("chat_id", request.chat_id.clone())
                .part(field, part);
            if let Some(caption) = request.caption.as_deref() {
                form = form.text("caption", caption.to_owned());
            }
            if let Some(thread_id) = request.message_thread_id {
                form = form.text("message_thread_id", thread_id.to_string());
            }

            let client = self.upload_client(timeouts)?;
            let url = self.method_url(token, method);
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
            // Layers: the send itself, the watchdog's classification of the first
            // deadline, and the caller's cancellation token.
            let outcome: Result<TelegramResponse, TelegramError> = tokio::select! {
                result = async {
                    tokio::select! {
                        result = upload => result,
                        error = upload_watchdog(Arc::clone(&tracker), timeouts.clone()) => Err(error),
                    }
                } => result,
                () = cancellation.cancelled() => Err(TelegramError::UploadCancelled),
            };
            match outcome {
                Ok(response) => {
                    emit_upload_progress(&progress, UploadStage::Confirmed);
                    Ok(response)
                }
                Err(error) => Err(error),
            }
        }
        .await;
        (outcome, progress_from_phase(tracker.phase()))
    }

    /// Streams one media file to the Bot API over `multipart/form-data`
    /// (plan TG-02) and returns the parsed response.
    ///
    /// Use [`ReqwestTelegramTransport::send_upload_attempt`] when the send is
    /// driven by the outbox: that variant also reports what is known about the
    /// request when it fails.
    pub async fn send_upload<P>(
        &self,
        token: &BotToken,
        request: &UploadRequest,
        timeouts: &UploadTimeouts,
        cancellation: &CancellationToken,
        on_progress: P,
    ) -> Result<TelegramResponse, TelegramError>
    where
        P: FnMut(UploadStage) + Send + 'static,
    {
        self.send_upload_outcome(token, request, timeouts, cancellation, on_progress)
            .await
            .0
    }

    /// One media attempt as the outbox driver needs it.
    ///
    /// On success the confirmed message id (and any per-item file ids) are
    /// extracted; on failure the request progress comes from the body tracker,
    /// so [`run_claimed_attempt`] never has to guess it.
    pub async fn send_upload_attempt<P>(
        &self,
        token: &BotToken,
        request: &UploadRequest,
        timeouts: &UploadTimeouts,
        cancellation: &CancellationToken,
        on_progress: P,
    ) -> Result<SendAttemptSuccess, SendAttemptError>
    where
        P: FnMut(UploadStage) + Send + 'static,
    {
        let (outcome, progress) = self
            .send_upload_outcome(token, request, timeouts, cancellation, on_progress)
            .await;
        let response = outcome.map_err(|error| SendAttemptError::new(error, progress))?;
        let telegram_message_id = response.result_message_id().ok_or_else(|| {
            // `ok: true` without a message id cannot confirm which message was
            // created, so the outcome stays unknown instead of being guessed.
            SendAttemptError::new(
                TelegramError::Transport(
                    "Telegram confirmed the request but returned no message id".to_owned(),
                ),
                RequestProgress::Sent,
            )
        })?;
        let file_ids = response.result_file_ids();
        let delivered_messages = response.result_delivered_messages();
        let results_json = if file_ids.is_empty() && delivered_messages.is_empty() {
            None
        } else {
            Some(
                serde_json::json!({
                    "message_ids": response.result_message_ids(),
                    "file_ids": file_ids,
                    "messages": delivered_messages,
                })
                .to_string(),
            )
        };
        Ok(SendAttemptSuccess {
            telegram_message_id,
            results_json,
        })
    }
}
