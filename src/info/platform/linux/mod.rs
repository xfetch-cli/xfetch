//! Linux implementations of OS-specific probes.
//!
//! Contract: every file exposes the same function names as `macos/` and
//! `windows/`, and `crate::info::platform` re-exports the active one.

pub mod battery;
pub mod datetime;
pub mod gpu;
#[cfg(unix)]
pub mod live;
pub mod network;
pub mod os_release;
pub mod packages;
mod xpm;

#[cfg(not(target_os = "android"))]
pub use battery::get_battery_info;
pub use datetime::get_datetime_info;
#[cfg(not(target_os = "android"))]
pub use gpu::get_gpu_info;
pub use gpu::gpu_fields;
pub use network::get_local_ip_info;
#[cfg(not(target_os = "android"))]
pub use packages::get_packages_breakdown;
