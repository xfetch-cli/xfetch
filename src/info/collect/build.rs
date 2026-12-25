use crate::config::Config;
use crate::info::hardware;
#[cfg(target_os = "linux")]
use crate::info::platform;
use crate::info::software;
use crate::info::system;
use crate::info::types::Info;
use crate::info::{get_host_name, get_kernel_info, get_os_info, get_uptime_info};
use std::collections::HashMap;

use super::cpu_extras::CpuPart;
use super::extra_info;
use super::peripherals::Peripheral;
use super::snapshot::Snapshot;

pub(super) struct Runtime {
    pub gpu: Vec<String>,
    pub battery: String,
    pub datetime: String,
    pub packages: String,
    pub packages_breakdown: Vec<(String, String)>,
    pub public_ip: String,
    pub plugin_info: HashMap<String, Vec<String>>,
}

pub(super) fn info(
    #[cfg_attr(not(target_os = "linux"), allow(unused_variables))] config: &Config,
    snapshot: &Snapshot,
    runtime: Runtime,
    cpu: CpuPart,
    peripherals: Peripheral,
) -> Info {
    let sys = snapshot.sys.as_ref();
    let disks = snapshot.disks.as_ref();
    let networks = snapshot.networks.as_ref();
    let (
        extra,
        extra_info::InfoParts {
            cpu_temperature,
            cpu_power,
            disk_health,
            disk_io,
            disk_inodes,
            dns_servers,
            wifi,
        },
    ) = extra_info::combine(cpu, peripherals);
    Info {
        #[cfg(target_os = "linux")]
        os: platform::wsl::decorate_os(get_os_info(), config.os_wsl_style.as_deref()),
        #[cfg(not(target_os = "linux"))]
        os: get_os_info(),
        kernel: get_kernel_info(),
        host_name: get_host_name(),
        shell: software::get_shell_info(),
        terminal: software::get_terminal_info(),
        cpu: sys.map(hardware::get_cpu_info).unwrap_or_default(),
        cpu_temperature,
        cpu_power,
        gpu: runtime.gpu,
        memory: sys.map(hardware::get_memory_info).unwrap_or_default(),
        swap: sys.map(hardware::get_swap_info).unwrap_or_default(),
        disks: disks.map(hardware::get_disk_info).unwrap_or_default(),
        disk_health,
        disk_io,
        disk_inodes,
        battery: runtime.battery,
        uptime: get_uptime_info(),
        packages: runtime.packages,
        packages_breakdown: runtime.packages_breakdown,
        desktop: software::get_desktop_info(),
        user: software::get_user_info(),
        datetime: runtime.datetime,
        local_ip: networks
            .map(system::get_local_ip_info)
            .unwrap_or_else(|| "127.0.0.1".to_string()),
        local_ip_v6: networks
            .map(system::get_ipv6_info)
            .unwrap_or_else(|| "N/A".to_string()),
        public_ip: runtime.public_ip,
        network_interfaces: networks
            .map(system::get_network_interfaces_info)
            .unwrap_or_else(|| "N/A".to_string()),
        dns_servers,
        wifi,
        plugin_info: runtime.plugin_info,
        extra,
    }
}
