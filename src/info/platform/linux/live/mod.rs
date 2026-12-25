//! Live-refresh policy for Linux (used by `ui::live`).
//!
//! All default modules are cheap here: battery reads `/sys/class/power_supply`
//! and datetime runs `date`, both fast enough for a 2-second tick.

mod policy;

pub use policy::{DEFAULT_LIVE_REFRESH_SECS, live_policy};

#[cfg(test)]
mod tests;
