//! Record and configuration exchange commands: export, preview, apply and import.
//!
//! The record path revalidates the exchange document, probes local media evidence
//! and commits through Storage; the configuration path exchanges only non-secret
//! settings. Command names, argument shapes, serialized fields and error strings
//! are the registered IPC contract and must not change here.

mod configuration_exchange;
mod export;
mod import_document;
mod import_evidence;
mod record_exchange;
#[cfg(test)]
mod tests;

pub(crate) use configuration_exchange::*;
use import_evidence::record_import_media_probe;
pub(crate) use record_exchange::*;
