//! Live-refresh policy for macOS (used by `ui::live`).
//!
//! Battery (`pmset -g batt`) is a light subprocess on macOS, so it stays in
//! the defaults with a slightly slower tick than Linux.

mod policy;

#[allow(unused_imports)]
pub use policy::{DEFAULT_LIVE_REFRESH_SECS, live_policy};

#[cfg(test)]
mod tests;
