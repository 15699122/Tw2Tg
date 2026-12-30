//! Account batch discovery persistence and dispatch selection.
//!
//! The Sidecar `discover` command only streams Tweet candidates. Everything
//! after that is owned here: the filter schema persisted in
//! `archive_batches.filters_json`, durable candidate persistence, stable
//! identity binding, already-archived skip verification against committed
//! archive facts, and the bounded candidate list handed to the job executor.
//!
//! A batch decides *which* Tweets to archive. The archive completeness decision
//! stays with the single-Tweet commit path (`ArchiveService`), so a skip here
//! only means "this Tweet already has a committed directory containing every
//! recorded media file", never "the download is complete".
//!
//! The Desktop intake (Tauri commands and the dispatch worker) is wired in the
//! following batch, so the module keeps the executor-module convention of
//! allowing not-yet-called production code. Its behavior is covered by the
//! module tests below.
#![allow(dead_code)]

// Only `storage_error` remains in this module; the imports below are used by the
// regression tests that still live here.
use xarchive_storage::StorageError;

#[cfg(test)]
use crate::executor::CancellationToken;
#[cfg(test)]
use std::collections::HashMap;
#[cfg(test)]
use std::sync::{Arc, Mutex as StdMutex};
#[cfg(test)]
use std::thread;
#[cfg(test)]
use std::time::Duration;
#[cfg(test)]
#[cfg_attr(not(unix), allow(unused_imports))]
use xarchive_core::JobState;
#[cfg(test)]
#[cfg_attr(not(unix), allow(unused_imports))]
use xarchive_sidecar_supervisor::SidecarSupervisor;
#[cfg(test)]
use xarchive_storage::{Database, FileStore};

mod discovery;
mod dispatch;
mod selection;
mod submission;

// Compatibility re-exports: discovery and selection moved to `batch/`
// submodules, but the parent（以及同级子模块）继续用 `crate::batch::<name>` 与
// `super::<name>` 访问。作用域与迁移前一致 (`pub(crate)` 或模块私有)，没有
// 放宽任何项。
#[allow(unused_imports)]
pub(in crate::batch) use discovery::discovery_error_code;
#[allow(unused_imports)]
pub(crate) use discovery::{
    DiscoverySummary, SKIP_AFTER_RANGE, SKIP_ALREADY_ARCHIVED, SKIP_BEFORE_RANGE,
    SKIP_BEYOND_LIMIT, SKIP_NO_MEDIA, SKIP_REPOST, abnormal_empty_stop_reason, candidate_record,
    discovery_request, format_discovery_stats_summary, persist_discovered_candidates,
    run_account_discovery,
};
#[allow(unused_imports)]
pub(crate) use selection::{
    BatchFilters, candidate_archive_request, candidate_archive_request_with_tags,
    select_dispatch_candidates,
};
#[allow(unused_imports)]
pub(in crate::batch) use selection::{mark_candidates_filtered_limit, select_eligible_candidates};
// The submission contract stays available to the parent and to `dispatch` at its
// original private reach.
#[allow(unused_imports)]
pub(in crate::batch) use submission::{inherited_execution_spec, metadata_batch_settings};
// The coordinator entry points keep their original `pub(crate)` reach because
// `commands` and the runtime call them through `crate::batch::<name>`.
#[allow(unused_imports)]
pub(crate) use dispatch::{
    BatchDispatchPass, dispatch_batch_pass, spawn_account_batch, spawn_batch_dispatch,
};
// Reached only by this module's remaining regression tests, which still live in
// `batch.rs`. Scope stays inside `crate::batch`.
#[allow(unused_imports)]
pub(in crate::batch) use dispatch::{BatchCancellationGuard, reconcile_batch_candidates};

/// Keep a persisted error message bounded; the batch row is user-visible.
fn truncate_message(message: &str) -> String {
    message.chars().take(4000).collect()
}

fn storage_error(context: &str, error: StorageError) -> String {
    format!("{context}: {error}")
}

#[cfg(test)]
mod backfill_dispatch_tests;
#[cfg(test)]
mod d1_batch_tests;
#[cfg(test)]
mod tests;
