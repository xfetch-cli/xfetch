/// Refresh policy for the live daemon (`daemon_live` in config): which module
/// keys are cheap to re-probe and the default interval in seconds. Each OS
/// folder picks its own — e.g. Windows battery runs `wmic`/PowerShell, so it
/// is excluded from the defaults there.
///
/// The live daemon itself is unix-only (`ui::live` is `#[cfg(unix)]`), so the
/// whole policy machinery is too.
#[cfg(unix)]
pub struct LivePolicy {
    pub modules: &'static [&'static str],
    pub default_refresh_secs: u64,
}

/// Per-OS live-refresh policy, used by `ui::live`. The live daemon itself is
/// platform-agnostic; only this cadence/module choice is per-OS.
#[cfg(unix)]
pub fn live_policy() -> LivePolicy {
    #[cfg(target_os = "linux")]
    {
        super::linux::live::live_policy()
    }
    #[cfg(target_os = "macos")]
    {
        super::macos::live::live_policy()
    }
    #[cfg(target_os = "windows")]
    {
        super::windows::live::live_policy()
    }
}
