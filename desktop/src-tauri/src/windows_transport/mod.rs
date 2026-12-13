//! Windows Named Pipe transport and per-user Native Messaging registration.
//! This module is deliberately Windows-only; the browser protocol stays shared.

mod pipe_server;
mod registration;
#[cfg(test)]
mod tests;

pub(crate) use pipe_server::{DesktopTransportServer, transport_endpoint};
#[cfg(test)]
use registration::*;
pub(crate) use registration::{native_host_registered, register_or_repair, unregister};
