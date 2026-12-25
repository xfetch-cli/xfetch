/// Optional module values backed by the extended probes.
#[derive(Debug, Clone, Default)]
pub struct ExtraInfo {
    pub cpu_vendor: String,
    pub cpu_microcode: String,
    pub cpu_topology: String,
    pub cpu_caches: String,
    pub virtualization: String,
    pub cgroup: String,
    pub disk_partitions: String,
    pub interface_links: String,
    pub neighbors: String,
    pub power_supplies: String,
    pub sensors: String,
    pub firmware: String,
    pub memory_hardware: String,
    pub pci_devices: String,
    pub displays: String,
    pub storage_devices: String,
}
