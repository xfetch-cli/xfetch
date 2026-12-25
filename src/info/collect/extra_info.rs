use crate::info::extra::ExtraInfo;

use super::cpu_extras::CpuPart;
use super::peripherals::Peripheral;

pub(super) struct InfoParts {
    pub cpu_temperature: String,
    pub cpu_power: String,
    pub disk_health: String,
    pub disk_io: String,
    pub disk_inodes: String,
    pub dns_servers: String,
    pub wifi: String,
}

pub(super) fn combine(cpu: CpuPart, peripherals: Peripheral) -> (ExtraInfo, InfoParts) {
    let parts = InfoParts {
        cpu_temperature: cpu.temperature,
        cpu_power: cpu.power,
        disk_health: peripherals.disk_health,
        disk_io: peripherals.disk_io,
        disk_inodes: peripherals.disk_inodes,
        dns_servers: peripherals.dns_servers,
        wifi: peripherals.wifi,
    };
    let extra = ExtraInfo {
        cpu_vendor: cpu.vendor,
        cpu_microcode: cpu.microcode,
        cpu_topology: cpu.topology,
        cpu_caches: cpu.caches,
        virtualization: cpu.virtualization,
        cgroup: cpu.cgroup,
        disk_partitions: peripherals.disk_partitions,
        interface_links: peripherals.interface_links,
        neighbors: peripherals.neighbors,
        power_supplies: peripherals.power_supplies,
        sensors: peripherals.sensors,
        firmware: peripherals.firmware,
        memory_hardware: peripherals.memory_hardware,
        pci_devices: peripherals.pci_devices,
        displays: peripherals.displays,
        storage_devices: peripherals.storage_devices,
    };
    (extra, parts)
}
