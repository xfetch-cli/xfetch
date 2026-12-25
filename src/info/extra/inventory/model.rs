#[derive(Debug, Default)]
pub(crate) struct HardwareReport {
    pub firmware: String,
    pub memory_hardware: String,
    pub pci_devices: String,
    pub displays: String,
    pub storage_devices: String,
    pub power_supplies: String,
    pub sensors: String,
}
