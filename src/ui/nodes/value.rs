use crate::info::Info;

pub(super) const PALETTE_KEY: &str = "palette";
const HEADER_KEY: &str = "header";
const SEP_KEY: &str = "sep";
const SEPARATOR: &str = "---";
const UNKNOWN_FALLBACK: &str = "Unknown";

pub(crate) fn get_module_value(info: &Info, key: &str) -> Option<String> {
    match key {
        "os" => Some(info.os.clone()),
        "kernel" => Some(info.kernel.clone()),
        "hostname" | "host" => Some(info.host_name.clone()),
        "wm" => Some(info.desktop.clone()),
        "packages" => Some(info.packages.clone()),
        key if key.starts_with("packages:") => {
            let name = key.strip_prefix("packages:")?;
            info.packages_breakdown
                .iter()
                .find(|(cmd, _)| cmd == name)
                .map(|(_, val)| val.clone())
        }
        "shell" => Some(info.shell.clone()),
        "cpu" => Some(info.cpu.clone()),
        "cpu:temp" => Some(info.cpu_temperature.clone()),
        "cpu:power" => Some(info.cpu_power.clone()),
        "cpu:vendor" => Some(info.extra.cpu_vendor.clone()),
        "cpu:microcode" => Some(info.extra.cpu_microcode.clone()),
        "cpu:topology" => Some(info.extra.cpu_topology.clone()),
        "cpu:caches" => Some(info.extra.cpu_caches.clone()),
        "virtualization" => Some(info.extra.virtualization.clone()),
        "cgroup" => Some(info.extra.cgroup.clone()),
        "gpu" => {
            if info.gpu.is_empty() {
                Some(UNKNOWN_FALLBACK.to_string())
            } else {
                Some(info.gpu.join(" / "))
            }
        }
        "memory" => Some(info.memory.clone()),
        "swap" => Some(info.swap.clone()),
        "disk" => {
            if info.disks.is_empty() {
                Some(UNKNOWN_FALLBACK.to_string())
            } else {
                Some(info.disks[0].clone())
            }
        }
        "disk:health" => Some(info.disk_health.clone()),
        "disk:io" => Some(info.disk_io.clone()),
        "disk:inodes" => Some(info.disk_inodes.clone()),
        "disk:partitions" => Some(info.extra.disk_partitions.clone()),
        "disk:devices" => Some(info.extra.storage_devices.clone()),
        "battery" => Some(info.battery.clone()),
        "power_supplies" => Some(info.extra.power_supplies.clone()),
        "sensors" => Some(info.extra.sensors.clone()),
        "firmware" => Some(info.extra.firmware.clone()),
        "memory:hardware" => Some(info.extra.memory_hardware.clone()),
        "pci" => Some(info.extra.pci_devices.clone()),
        "displays" => Some(info.extra.displays.clone()),
        "uptime" => Some(info.uptime.clone()),
        "terminal" => Some(info.terminal.clone()),
        "user" => Some(info.user.clone()),
        "datetime" => Some(info.datetime.clone()),
        "local_ip" => Some(info.local_ip.clone()),
        "local_ip:v6" => Some(info.local_ip_v6.clone()),
        "public_ip" => Some(info.public_ip.clone()),
        "interfaces" => Some(info.network_interfaces.clone()),
        "interfaces:link" => Some(info.extra.interface_links.clone()),
        "neighbors" => Some(info.extra.neighbors.clone()),
        "dns" => Some(info.dns_servers.clone()),
        "wifi" => Some(info.wifi.clone()),
        PALETTE_KEY => None,
        HEADER_KEY => Some(format!("{}@{}", info.user, info.host_name)),
        SEP_KEY => Some(SEPARATOR.to_string()),
        _ => None,
    }
}
