//! OS-specific probes, one folder per platform plus `shared/` machinery.
//!
//! Every per-OS folder exposes the same functions: `get_gpu_info()`,
//! `get_battery_info()`, `get_datetime_info()`, `get_packages_breakdown()`,
//! `get_local_ip_info()` (plus logo-catalog helpers per platform). Only the
//! active platform is compiled (`#[cfg(target_os)]`), so code that touches
//! another OS never enters the build.

pub mod shared;

/// Android-specific overrides on top of the shared Linux backend.
#[cfg(target_os = "android")]
pub mod android;
/// Android reuses the Linux probes (`/proc`, `/sys`, ...) and overrides the
/// pieces that differ in `android/`; `linux/` stays Linux-only.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "windows")]
pub mod windows;
/// Compiled on Linux too (WSL *is* Linux); dispatched at runtime.
#[cfg(target_os = "linux")]
pub mod wsl;

#[cfg(target_os = "android")]
pub use android::*;
#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(target_os = "macos")]
pub use macos::*;
/// Windows re-exports the four probes from `windows/mod.rs`; the network probe
/// lives in its own module, so it is re-exported here to keep the same
/// `platform::get_local_ip_info` surface as the other OSes.
#[cfg(target_os = "windows")]
pub use windows::network::get_local_ip_info;
#[cfg(target_os = "windows")]
pub use windows::*;

/// Logo catalog category for the running OS (`--gen-config`).
///
/// The catalog only ships `linux`, `macos` and `windows` categories, so
/// Android resolves against the Linux category (and its default logo) until
/// dedicated Android art is added.
pub fn logo_category() -> &'static str {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        "linux"
    }
    #[cfg(target_os = "macos")]
    {
        "macos"
    }
    #[cfg(target_os = "windows")]
    {
        "windows"
    }
}

/// `(ID, ID_LIKE)` for the running OS, used by the logo catalog resolution.
/// On Linux these come from `/etc/os-release` (lowercased); on native Android
/// the id is `android` plus a version candidate; on macOS/Windows the base id
/// plus a version-specific candidate (e.g. `macos-ventura`, `windows-11`) when
/// the version can be mapped.
pub fn detect_os_ids() -> (String, Vec<String>) {
    #[cfg(target_os = "linux")]
    {
        linux::os_release::detect_os_ids()
    }
    #[cfg(target_os = "android")]
    {
        android::os_release::detect_os_ids()
    }
    #[cfg(target_os = "macos")]
    {
        macos::version::detect_os_ids()
    }
    #[cfg(target_os = "windows")]
    {
        let mut ids = Vec::new();
        if let Ok(v) = sinf::system::System::os_version()
            && let Some(specific) = windows::version::windows_version_id(&v)
        {
            ids.push(specific.to_string());
        }
        ("windows".to_string(), ids)
    }
}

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
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        linux::live::live_policy()
    }
    #[cfg(target_os = "macos")]
    {
        macos::live::live_policy()
    }
    #[cfg(target_os = "windows")]
    {
        windows::live::live_policy()
    }
}
