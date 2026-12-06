//! Android backend.
//!
//! Android shares the Linux probes (`/proc`, `/sys`, ...) and only overrides
//! the pieces that differ: OS identification, the Termux package database,
//! battery naming and GPU discovery. Shared probes are re-exported from
//! `linux/` so the platform contract stays identical to the other OSes.

pub use crate::info::platform::linux::{get_datetime_info, get_local_ip_info, gpu_fields};

pub mod battery;
pub mod gpu;
pub mod os_release;
pub mod packages;

pub use battery::get_battery_info;
pub use gpu::get_gpu_info;
pub use packages::get_packages_breakdown;
