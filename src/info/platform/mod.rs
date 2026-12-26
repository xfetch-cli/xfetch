//! OS-specific probes, one folder per platform plus `shared/` machinery.
//!
//! Every per-OS folder exposes the same functions: `get_gpu_info()`,
//! `get_battery_info()`, `get_datetime_info()`, `get_packages_breakdown()`,
//! `get_local_ip_info()` (plus logo-catalog helpers per platform). Only the
//! active platform is compiled (`#[cfg(target_os)]`), so code that touches
//! another OS never enters the build.

mod identity;
#[cfg(unix)]
mod policy;

pub mod shared;

#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "windows")]
pub mod windows;
/// Compiled on Linux too (WSL *is* Linux); dispatched at runtime.
#[cfg(target_os = "linux")]
pub mod wsl;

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

pub use identity::{detect_os_ids, logo_category};
#[cfg(unix)]
pub use policy::{LivePolicy, live_policy};

pub fn supports_parallel_branches() -> bool {
    cfg!(target_os = "linux")
}

pub fn cli_fast_paths_enabled() -> bool {
    cfg!(target_os = "linux")
}
