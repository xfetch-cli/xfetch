use sinf::system::System;

use crate::info::unknown;

pub fn get_os_info() -> String {
    let name = System::name().unwrap_or_else(|_| unknown());
    let version = System::os_version().unwrap_or_default();
    let arch = std::env::consts::ARCH;
    if version.is_empty() {
        format!("{} {}", name, arch)
    } else {
        format!("{} {} {}", name, version, arch)
    }
}

pub fn get_kernel_info() -> String {
    System::kernel_version().unwrap_or_else(|_| unknown())
}

pub fn get_host_name() -> String {
    System::host_name().unwrap_or_else(|_| unknown())
}

pub fn get_uptime_info() -> String {
    let uptime = System::uptime().unwrap_or(0);
    let hours = uptime / 3600;
    let mins = (uptime % 3600) / 60;
    let hour_label = if hours == 1 { "hour" } else { "hours" };
    let min_label = if mins == 1 { "min" } else { "mins" };
    format!("{} {}, {} {}", hours, hour_label, mins, min_label)
}
