use std::pin::Pin;
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use futures_core::Stream;

use crate::contract::TelegramError;
use crate::retry_policy::RequestProgress;

use super::types::{UploadStage, UploadTimeouts};

/// Body phase used by the watchdog to pick the right layered deadline.
pub(super) const UPLOAD_PHASE_PRE_BODY: u8 = 0;
pub(super) const UPLOAD_PHASE_STREAMING: u8 = 1;
pub(super) const UPLOAD_PHASE_FINISHED: u8 = 2;

/// Watchdog re-check interval. Short enough that a phase transition (for
/// example the body finishing while a long stall deadline is pending) is
/// noticed promptly, and cheap because it only reads two atomics.
pub(super) const UPLOAD_WATCHDOG_TICK: Duration = Duration::from_millis(25);

/// Progress state shared between the body stream and the watchdog.
/// Bytes accumulated by the shared body progress sink.
pub(crate) struct UploadTracker {
    started: Instant,
    phase: AtomicU8,
    /// Milliseconds since `started` of the last body chunk (or of start).
    last_progress_ms: AtomicU64,
    /// Milliseconds since `started` when the body finished; `u64::MAX` while
    /// the body has not finished.
    finished_at_ms: AtomicU64,
    /// Cumulative body bytes and the expected total, reported as progress.
    bytes_sent: AtomicU64,
    total_bytes: AtomicU64,
}

impl UploadTracker {
    pub(crate) fn new() -> Self {
        Self {
            started: Instant::now(),
            phase: AtomicU8::new(UPLOAD_PHASE_PRE_BODY),
            last_progress_ms: AtomicU64::new(0),
            finished_at_ms: AtomicU64::new(u64::MAX),
            bytes_sent: AtomicU64::new(0),
            total_bytes: AtomicU64::new(0),
        }
    }

    /// Record the expected body size once it is known (the file was opened
    /// and verified). Only the total changes; no progress is implied.
    pub(super) fn set_total_bytes(&self, total: u64) {
        self.total_bytes.store(total, Ordering::Release);
    }

    /// The body produced bytes: the stall clock restarts and streaming is
    /// considered started.
    pub(crate) fn record_body_progress(&self, bytes: u64) {
        let elapsed = self.started.elapsed().as_millis() as u64;
        self.last_progress_ms.store(elapsed, Ordering::Release);
        self.bytes_sent.fetch_add(bytes, Ordering::AcqRel);
        if self.phase.load(Ordering::Acquire) == UPLOAD_PHASE_PRE_BODY {
            // Only the body streams perform this transition, so a benign
            // check-then-set is enough; the atomics provide visibility.
            self.phase.store(UPLOAD_PHASE_STREAMING, Ordering::Release);
        }
    }

    /// The whole body was handed to the transport: the stall rule stops and
    /// the server-processing clock starts.
    pub(crate) fn mark_body_finished(&self) {
        let elapsed = self.started.elapsed().as_millis() as u64;
        self.finished_at_ms.store(elapsed, Ordering::Release);
        self.phase.store(UPLOAD_PHASE_FINISHED, Ordering::Release);
    }

    pub(super) fn phase(&self) -> u8 {
        self.phase.load(Ordering::Acquire)
    }

    fn last_progress(&self) -> Duration {
        Duration::from_millis(self.last_progress_ms.load(Ordering::Acquire))
    }

    fn finished_at(&self) -> Duration {
        let value = self.finished_at_ms.load(Ordering::Acquire);
        if value == u64::MAX {
            self.started.elapsed()
        } else {
            Duration::from_millis(value)
        }
    }

    fn snapshot(&self) -> (u64, u64) {
        (
            self.bytes_sent.load(Ordering::Acquire),
            self.total_bytes.load(Ordering::Acquire),
        )
    }
}

/// Receives body progress from the tracked streams: bytes produced, and the
/// end of one item's body. A single-file send reports the end of the whole
/// request; an album reports it per item and finishes when the last one ends.
pub(super) trait BodyProgressSink: Send + Sync {
    fn on_chunk(&self, bytes: u64);
    fn on_item_finished(&self);
    /// Cumulative `(sent_bytes, total_bytes)` for `UploadStage::Uploading`.
    fn snapshot(&self) -> (u64, u64);
}

impl BodyProgressSink for UploadTracker {
    fn on_chunk(&self, bytes: u64) {
        self.record_body_progress(bytes);
    }

    fn on_item_finished(&self) {
        self.mark_body_finished();
    }

    fn snapshot(&self) -> (u64, u64) {
        UploadTracker::snapshot(self)
    }
}

/// Aggregate progress of an album body: the request is only finished when
/// every item's body has been handed over.
pub(super) struct AlbumProgress {
    started: Instant,
    total_items: u64,
    total_bytes: u64,
    finished_items: AtomicU64,
    bytes_sent: AtomicU64,
    /// Milliseconds since `started` of the last chunk, and of the last
    /// finished item, so the stall and server-processing rules work exactly as
    /// they do for a single-file body.
    last_progress_ms: AtomicU64,
    last_finish_ms: AtomicU64,
}

impl AlbumProgress {
    pub(super) fn new(total_items: u64, total_bytes: u64) -> Self {
        Self {
            started: Instant::now(),
            total_items,
            total_bytes,
            finished_items: AtomicU64::new(0),
            bytes_sent: AtomicU64::new(0),
            last_progress_ms: AtomicU64::new(0),
            last_finish_ms: AtomicU64::new(u64::MAX),
        }
    }

    pub(super) fn phase(&self) -> u8 {
        if self.finished_items.load(Ordering::Acquire) >= self.total_items {
            UPLOAD_PHASE_FINISHED
        } else if self.bytes_sent.load(Ordering::Acquire) > 0 {
            UPLOAD_PHASE_STREAMING
        } else {
            UPLOAD_PHASE_PRE_BODY
        }
    }

    fn last_progress(&self) -> Duration {
        Duration::from_millis(self.last_progress_ms.load(Ordering::Acquire))
    }

    fn last_finish(&self) -> Duration {
        let value = self.last_finish_ms.load(Ordering::Acquire);
        if value == u64::MAX {
            self.started.elapsed()
        } else {
            Duration::from_millis(value)
        }
    }
}

impl BodyProgressSink for AlbumProgress {
    fn on_chunk(&self, bytes: u64) {
        let elapsed = self.started.elapsed().as_millis() as u64;
        self.last_progress_ms.store(elapsed, Ordering::Release);
        self.bytes_sent.fetch_add(bytes, Ordering::AcqRel);
    }

    fn on_item_finished(&self) {
        let elapsed = self.started.elapsed().as_millis() as u64;
        self.last_finish_ms.store(elapsed, Ordering::Release);
        self.finished_items.fetch_add(1, Ordering::AcqRel);
    }

    fn snapshot(&self) -> (u64, u64) {
        (self.bytes_sent.load(Ordering::Acquire), self.total_bytes)
    }
}

/// The album counterpart of [`upload_watchdog`]: the same layered deadlines,
/// driven by the aggregate album phase.
pub(super) async fn album_watchdog(
    progress: Arc<AlbumProgress>,
    timeouts: UploadTimeouts,
) -> TelegramError {
    loop {
        let elapsed = progress.started.elapsed();
        let mut wake: Option<Duration> = None;
        match progress.phase() {
            UPLOAD_PHASE_FINISHED => {
                let deadline = progress.last_finish() + timeouts.server_processing;
                if elapsed >= deadline {
                    return TelegramError::UploadServerTimeout;
                }
                wake = Some(deadline);
            }
            UPLOAD_PHASE_STREAMING => {
                let deadline = progress.last_progress() + timeouts.body_stall;
                if elapsed >= deadline {
                    return TelegramError::UploadBodyStalled;
                }
                wake = Some(deadline);
            }
            _ => {}
        }
        if let Some(total) = timeouts.total {
            if elapsed >= total {
                return TelegramError::UploadDeadlineExceeded;
            }
            wake = Some(wake.map_or(total, |existing| existing.min(total)));
        }
        let sleep_for = match wake {
            Some(deadline) => deadline.saturating_sub(elapsed).min(UPLOAD_WATCHDOG_TICK),
            None => UPLOAD_WATCHDOG_TICK,
        };
        tokio::time::sleep(sleep_for).await;
    }
}

/// Waits until the first layered deadline fires and classifies it exactly.
///
/// Cancellation is handled by the caller's `select!`, so this future only
/// ever returns timeout classifications. Before the body starts streaming
/// only the overall deadline applies — connection setup is bounded by the
/// client's connect timeout instead.
pub(crate) async fn upload_watchdog(
    tracker: Arc<UploadTracker>,
    timeouts: UploadTimeouts,
) -> TelegramError {
    loop {
        let elapsed = tracker.started.elapsed();
        let mut wake: Option<Duration> = None;
        match tracker.phase() {
            UPLOAD_PHASE_STREAMING => {
                let deadline = tracker.last_progress() + timeouts.body_stall;
                if elapsed >= deadline {
                    return TelegramError::UploadBodyStalled;
                }
                wake = Some(deadline);
            }
            UPLOAD_PHASE_FINISHED => {
                let deadline = tracker.finished_at() + timeouts.server_processing;
                if elapsed >= deadline {
                    return TelegramError::UploadServerTimeout;
                }
                wake = Some(deadline);
            }
            _ => {}
        }
        if let Some(total) = timeouts.total {
            if elapsed >= total {
                return TelegramError::UploadDeadlineExceeded;
            }
            wake = Some(wake.map_or(total, |existing| existing.min(total)));
        }
        // Never sleep past a phase transition: a long stall deadline must not
        // hide an earlier server-processing or overall deadline.
        let sleep_for = match wake {
            Some(deadline) => deadline.saturating_sub(elapsed).min(UPLOAD_WATCHDOG_TICK),
            None => UPLOAD_WATCHDOG_TICK,
        };
        tokio::time::sleep(sleep_for).await;
    }
}

pub(super) type UploadProgressCallback = Box<dyn FnMut(UploadStage) + Send>;

pub(super) fn emit_upload_progress(
    progress: &Mutex<UploadProgressCallback>,
    stage: UploadStage,
) {
    let mut callback = progress.lock().expect("upload progress callback");
    callback(stage);
}

/// Wraps the file reader so the transport observes byte-level progress (the
/// stall clock) and can report the `Uploading`/`AwaitingResult` stages.
///
/// The wrapper is pull-based: exactly one chunk is read per poll, so memory
/// stays bounded regardless of file size.
pub(super) struct TrackedUploadStream {
    pub(super) inner: tokio_util::io::ReaderStream<tokio::fs::File>,
    pub(super) progress_sink: Arc<dyn BodyProgressSink>,
    pub(super) progress: Arc<Mutex<UploadProgressCallback>>,
    pub(super) finished: bool,
}

impl Stream for TrackedUploadStream {
    type Item = std::io::Result<bytes::Bytes>;

    fn poll_next(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        match Pin::new(&mut this.inner).poll_next(context) {
            Poll::Ready(Some(Ok(bytes))) => {
                this.progress_sink.on_chunk(bytes.len() as u64);
                let (sent_bytes, total_bytes) = this.progress_sink.snapshot();
                emit_upload_progress(
                    &this.progress,
                    UploadStage::Uploading {
                        sent_bytes,
                        total_bytes,
                    },
                );
                Poll::Ready(Some(Ok(bytes)))
            }
            Poll::Ready(Some(Err(error))) => Poll::Ready(Some(Err(error))),
            Poll::Ready(None) => {
                if !this.finished {
                    this.finished = true;
                    this.progress_sink.on_item_finished();
                    emit_upload_progress(&this.progress, UploadStage::AwaitingResult);
                }
                Poll::Ready(None)
            }
            Poll::Pending => Poll::Pending,
        }
    }
}

/// Maps a body tracker phase to what is known about the request when it ends.
///
/// This is the only honest source for that value: guessing it would either
/// re-send an accepted message or treat an unsent one as lost (plan TG-04).
pub(super) fn progress_from_phase(phase: u8) -> RequestProgress {
    match phase {
        UPLOAD_PHASE_FINISHED => RequestProgress::Sent,
        UPLOAD_PHASE_STREAMING => RequestProgress::Partial,
        _ => RequestProgress::NotSent,
    }
}
