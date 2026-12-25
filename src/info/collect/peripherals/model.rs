pub(crate) struct Peripheral {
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
    pub disk_health: String,
    pub disk_io: String,
    pub disk_inodes: String,
    pub dns_servers: String,
    pub wifi: String,
}

pub(crate) struct HardwareFields {
    pub power_supplies: String,
    pub sensors: String,
    pub firmware: String,
    pub memory_hardware: String,
    pub pci_devices: String,
    pub displays: String,
    pub storage_devices: String,
}
