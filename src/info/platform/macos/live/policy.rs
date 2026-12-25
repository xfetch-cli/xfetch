use crate::info::platform::LivePolicy;

/// Default refresh cadence (seconds) for the live daemon on macOS.
pub const DEFAULT_LIVE_REFRESH_SECS: u64 = 3;

pub fn live_policy() -> LivePolicy {
    LivePolicy {
        modules: &[
            "cpu", "memory", "swap", "disk", "battery", "uptime", "datetime",
        ],
        default_refresh_secs: DEFAULT_LIVE_REFRESH_SECS,
    }
}
