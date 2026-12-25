/// Modules refreshed by the live daemon on Windows by default.
pub const LIVE_MODULES: &[&str] = &["cpu", "memory", "swap", "disk", "uptime", "datetime"];

/// Default refresh cadence (seconds) for the live daemon on Windows.
pub const DEFAULT_LIVE_REFRESH_SECS: u64 = 5;
