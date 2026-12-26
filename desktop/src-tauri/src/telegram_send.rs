//! Telegram sending core (plan TG-06 shared part).
//!
//! The Desktop runtime decides *when* this runs; this module owns *how* a
//! finished archive becomes queued sends and how due entries are executed.
//! Automatic sending stays off until the user enables it (plan §2.1), so the
//! archive path calls [`queue_archive_sends`] only behind
//! [`auto_send_enabled`].
//!
//! An outbox row stores archive-relative media paths. The desktop resolves
//! those paths against recorded archive facts before any transport request.

#![allow(dead_code)] // Consumed by the Telegram settings/send surface (Batch B).

// Kept for this module's own regression tests and the predicate below.
#[cfg(test)]
use std::sync::Arc;
#[cfg(test)]
use std::time::Duration;
#[cfg(test)]
use xarchive_storage::Database;
#[cfg(test)]
use xarchive_telegram::{BotToken, SendPayload};

use crate::config::TelegramConfig;

mod credentials;
mod delivery;
mod intent_planning;
mod ledger_bridge;
mod payload;
mod runner;

// Compatibility re-exports: the items moved to the child modules, but every
// caller keeps using `crate::telegram_send::<name>`. Some of them are currently
// reached only from tests, so a non-test build would report the re-export as
// unused; the module already carries `#![allow(dead_code)]` for the same
// "consumed later by the settings/send surface" reason.
#[cfg_attr(not(test), allow(unused_imports))]
pub use credentials::{
    activate_verified_credential, activate_verified_credential_with_policy,
    apply_credential_resume_policy,
};
#[cfg_attr(not(test), allow(unused_imports))]
pub use intent_planning::{
    ArchiveSendIntent, queue_archive_sends, queue_manual_archive_sends,
    queue_persisted_archive_sends, reconcile_archived_send_intents,
};
// Public alias kept at the original path; callers use it as a return type only,
// so a build without callers reports it as unused just like the other
// `#![allow(dead_code)]` surface in this module.
#[allow(unused_imports)]
pub use intent_planning::ArchivedIntentQueueResult;
// Plan-building helper kept inside the `telegram_send` subtree. The parent's own
// regression tests still drive it, and a sibling private item is not reachable
// from a child module. The definition is `pub(in crate::telegram_send)`, so this
// re-export adds no scope beyond the module subtree.
#[allow(unused_imports)]
pub(in crate::telegram_send) use delivery::{invalid_file_id, upload_timeouts};
#[allow(unused_imports)]
pub(in crate::telegram_send) use intent_planning::archive_plan_entries;
#[cfg_attr(not(test), allow(unused_imports))]
pub use payload::{recover_expired_claims, resolve_archived_payload, restore_payload_from_entry};
// Runner-side and test-side helpers that stay in `delivery`: the claim loop and
// the regression tests reach them from the parent module, which cannot see a
// sibling's private items. Scope is `pub(in crate::telegram_send)` end to end.
#[allow(unused_imports)]
pub(in crate::telegram_send) use delivery::{
    cache_key, cached_file_id, evict_rejected_files, execute_payload, store_confirmed_files,
};
#[allow(unused_imports)]
pub(in crate::telegram_send) use runner::run_due_sends_with_clock;
#[cfg_attr(not(test), allow(unused_imports))]
pub use runner::{SendRunSummary, run_active_archived_sends, run_due_sends};
// `run_active_archived_sends_cooperative` is `pub(crate)` (telegram_worker.rs
// calls it), so it must stay reachable at the original path with that scope.
pub(crate) use runner::run_active_archived_sends_cooperative;
#[allow(unused_imports)]
pub(in crate::telegram_send) use runner::{
    claim_token, entry_payload, with_claim_heartbeat, with_claim_heartbeat_interval,
};

/// Whether automatic sending may queue work after an archive.
///
/// Both switches must be on and a target must exist: automatic sending is
/// never implied by merely having Telegram configured.
pub fn auto_send_enabled(config: &TelegramConfig) -> bool {
    !config.migration_pending
        && config.enabled
        && config.auto_send_on_archive
        && !config.chat_id.trim().is_empty()
}

#[cfg(test)]
mod tests;
