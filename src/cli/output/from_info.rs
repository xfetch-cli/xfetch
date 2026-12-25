use super::JSON_SCHEMA_VERSION;
use super::fetch::{FetchJson, PackageCount};
use crate::info::Info;
use console::strip_ansi_codes;
use std::collections::BTreeMap;

fn non_empty(value: &str) -> Option<String> {
    (!value.is_empty()).then(|| value.to_string())
}

impl FetchJson {
    pub fn from_info(info: &Info, benchmark: Vec<String>) -> Self {
        let packages_breakdown = info
            .packages_breakdown
            .iter()
            .map(|(manager, count)| PackageCount {
                manager: manager.clone(),
                count: count.clone(),
            })
            .collect();
        let plugins: BTreeMap<String, Vec<String>> = info
            .plugin_info
            .iter()
            .map(|(key, lines)| {
                (
                    key.clone(),
                    lines
                        .iter()
                        .map(|line| strip_ansi_codes(line).to_string())
                        .collect(),
                )
            })
            .collect();

        Self {
            schema_version: JSON_SCHEMA_VERSION,
            name: "xfetch",
            version: env!("CARGO_PKG_VERSION"),
            os: info.os.clone(),
            kernel: info.kernel.clone(),
            hostname: info.host_name.clone(),
            user: info.user.clone(),
            shell: info.shell.clone(),
            terminal: info.terminal.clone(),
            desktop: info.desktop.clone(),
            cpu: info.cpu.clone(),
            cpu_temperature: non_empty(&info.cpu_temperature),
            cpu_power: non_empty(&info.cpu_power),
            cpu_vendor: non_empty(&info.extra.cpu_vendor),
            cpu_microcode: non_empty(&info.extra.cpu_microcode),
            cpu_topology: non_empty(&info.extra.cpu_topology),
            cpu_caches: non_empty(&info.extra.cpu_caches),
            virtualization: non_empty(&info.extra.virtualization),
            cgroup: non_empty(&info.extra.cgroup),
            gpu: info.gpu.clone(),
            memory: info.memory.clone(),
            swap: info.swap.clone(),
            disks: info.disks.clone(),
            disk_health: non_empty(&info.disk_health),
            disk_io: non_empty(&info.disk_io),
            disk_inodes: non_empty(&info.disk_inodes),
            disk_partitions: non_empty(&info.extra.disk_partitions),
            disk_devices: non_empty(&info.extra.storage_devices),
            power_supplies: non_empty(&info.extra.power_supplies),
            sensors: non_empty(&info.extra.sensors),
            firmware: non_empty(&info.extra.firmware),
            memory_hardware: non_empty(&info.extra.memory_hardware),
            pci: non_empty(&info.extra.pci_devices),
            displays: non_empty(&info.extra.displays),
            battery: info.battery.clone(),
            uptime: info.uptime.clone(),
            packages: info.packages.clone(),
            packages_breakdown,
            datetime: info.datetime.clone(),
            local_ip: info.local_ip.clone(),
            local_ip_v6: info.local_ip_v6.clone(),
            public_ip: info.public_ip.clone(),
            network_interfaces: info.network_interfaces.clone(),
            interface_links: non_empty(&info.extra.interface_links),
            neighbors: non_empty(&info.extra.neighbors),
            dns_servers: non_empty(&info.dns_servers),
            wifi: non_empty(&info.wifi),
            plugins,
            benchmark,
        }
    }
}
