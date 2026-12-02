//! Host-call dispatcher for WASI core-module guests.
//!
//! Core modules cannot use the component model's typed imports, so the host
//! exposes a single JSON-in/JSON-out entry point through the `xfetch` import
//! module:
//!
//! ```text
//! host_call(op_ptr, op_len, args_ptr, args_len) -> (len << 32) | ptr
//! ```
//!
//! The guest writes the operation name and a JSON argument object into its
//! linear memory, exports `xfetch_alloc(size) -> ptr` for the host to reserve
//! the response buffer, and reads the packed pointer/length from the return
//! value. Responses are always JSON objects:
//!
//! ```json
//! { "ok": true,  "value": { ... } }
//! { "ok": false, "error": { "kind": "denied", "message": "..." } }
//! ```
//!
//! Returning `0` means the host could not allocate the response at all.
//! Components bypass this layer and call the typed `host` interface directly;
//! both paths share the same capability policy and operation implementations.

pub mod exec;
pub mod http;

mod dispatch;
mod helpers;
mod logging;
mod protocol;
mod types;

pub use dispatch::{dispatch, dispatch_value};
pub use logging::log_message;
#[allow(unused_imports)]
pub use logging::{LOG_LEVEL_ENV, LogLevel, log_level};
pub use protocol::PROTOCOL_VERSION;
pub use types::{HostCallError, HostCallResult, HostContext, HostErrorKind};

pub(crate) use helpers::{parse_bytes, parse_timeout, require_str, to_base64};

#[cfg(test)]
pub(crate) use logging::level_from_wire;
#[cfg(test)]
use serde_json::json;
#[cfg(test)]
use std::time::{Duration, Instant};

#[cfg(test)]
mod tests;
