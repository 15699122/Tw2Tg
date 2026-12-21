//! Settings commands: network and proxy, theme, downloader arguments, output and
//! metadata output, application logging and the aria2/sidecar tool paths.
//!
//! The network view never returns a stored proxy credential, and the output and
//! downloader settings readers are shared with the batch and executor domains.
//! Command names, argument shapes, serialized fields and error strings are the
//! registered IPC contract and must not change here.

mod appearance;
mod downloader;
mod network;
mod notification;
mod output;

#[cfg(test)]
mod tests;

pub(crate) use appearance::*;
pub(crate) use downloader::*;
pub(crate) use network::*;
pub(crate) use notification::*;
pub(crate) use output::*;

use crate::RuntimeState;

/// Build the executor configuration for a candidate [`crate::config::AppConfig`].
///
/// Kept separate from `apply_network_config` so a setting can be applied to the
/// runtime *before* it is accepted durably: a replacement that cannot
/// initialize must not leave a persisted value behind.
pub(super) fn executor_config_for(
    state: &RuntimeState,
    config: &crate::config::AppConfig,
) -> crate::executor::ExecutorConfig {
    let database_path = state.executor.database_path().to_owned();
    crate::runtime::executor_config(
        &state.portable_root,
        config,
        database_path,
        state.cache_root.join("staging"),
        state.download_root.clone(),
    )
}
