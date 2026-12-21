//! Localised async streaming upload transport (plan TG-02).
//!
//! This module owns the upload half of the Bot API transport: layered upload
//! timeouts, ordered phase reporting, the pull-based streamed body, the album
//! watchdog and the per-media send call. It does not own the blocking control
//! client, the outbox state machine or any retry decision.
//!
//! The crate root re-exports every public item, so call sites are unchanged.

mod album;
mod multipart;
mod progress;
mod single;
mod types;

pub use album::{AlbumItemUpload, send_media_group_attempt};
pub use types::{TELEGRAM_UPLOAD_CHUNK_BYTES, UploadRequest, UploadStage, UploadTimeouts};

#[cfg(test)]
pub(crate) use progress::{UploadTracker, upload_watchdog};
#[cfg(test)]
pub(crate) use types::{upload_method, validate_upload_request};
