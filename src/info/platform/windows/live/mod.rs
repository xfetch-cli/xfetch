//! Live-refresh policy for Windows (`daemon_live`).
//!
//! The Windows daemon engine lives in `ui/win_daemon.rs`; this module only
//! declares the module set and cadence it defaults to. Battery is excluded
//! because it used to spawn `wmic`/PowerShell every tick — add it back with
//! `daemon_live_modules` if wanted.

mod policy;

pub use policy::{DEFAULT_LIVE_REFRESH_SECS, LIVE_MODULES};

#[cfg(test)]
mod tests;
