//! Subprocess machinery shared by the system probes and the
//! plugin/extension runners.
//!
//! All spawns go through `run_cmd_with_stdin_timeout`: pipes are drained on
//! detached reader threads with a bounded grace period (grandchildren that
//! inherited the pipe cannot hang the caller forever), the deadline kills the
//! whole process tree (Windows specifics in
//! `platform/windows/process.rs`), and stdin can be fed for the
//! plugin/extension JSON protocol.
//!
//! Historical note: this used to live in `info/platform/shared/commands.rs`;
//! it moved here so the plugin/extension runners can use it without creating
//! a module cycle (`info` already imports `plugins`). The old path is kept as
//! a re-export for backwards compatibility.

mod inner;
mod pipe;
mod precheck;
mod run;
mod timeout;
mod tree;

#[cfg(test)]
mod tests;

#[allow(unused_imports)]
pub use run::run_cmd_env_with_stdin_timeout;
pub use run::{run_cmd_with_stdin_and_env, run_cmd_with_stdin_timeout, run_cmd_with_timeout};
pub use timeout::{DEFAULT_GUEST_TIMEOUT_SECS, guest_timeout};
