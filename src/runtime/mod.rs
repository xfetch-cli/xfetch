//! Process-wide runtime flags shared by the CLI, addons and network probes.
//!
//! The flags are set once from the parsed CLI and are read-only afterwards.

mod capture;
mod command;
mod flags;
mod log;
mod warn;

#[cfg(test)]
mod tests;

#[allow(unused_imports)]
pub use capture::{CapturedOutput, capture_active, capture_output, replay_output};
pub use command::run_command_status;
#[allow(unused_imports)]
pub use flags::{
    LogLevel, RuntimeFlags, flags, init, log_json, log_level, no_color, offline, quiet, verbose,
};
#[allow(unused_imports)]
pub use log::{debug, error, info, log_at, trace, warn};
#[allow(unused_imports)]
pub use warn::warn_immediate;
