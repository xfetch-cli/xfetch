pub mod extra;
pub mod format;
pub mod hardware;
pub mod platform;
pub mod software;
pub mod system;

mod collect;
mod types;

pub use platform::shared::packages::packages_info_from_breakdown;
pub use platform::{get_battery_info, get_datetime_info, get_gpu_info, get_packages_breakdown};
pub use system::{get_host_name, get_kernel_info, get_os_info, get_uptime_info};
pub use types::Info;
pub(crate) use types::{b_to_gib, unknown};

#[cfg(test)]
mod tests;
