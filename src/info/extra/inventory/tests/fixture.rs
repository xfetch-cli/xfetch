use sinf::hardware::Hardware;
use std::collections::HashSet;

use super::{devices, firmware};

pub(super) fn keys(values: &[&str]) -> HashSet<String> {
    values.iter().map(|value| (*value).to_string()).collect()
}

pub(super) fn sample_hardware() -> Hardware {
    Hardware {
        bios: Some(firmware::bios()),
        board: Some(firmware::board()),
        chassis: Some(firmware::chassis()),
        memory_devices: devices::memory_devices(),
        network_devices: vec![],
        pci_devices: devices::pci_devices(),
        usb_devices: vec![],
        batteries: vec![],
        power_supplies: vec![],
        sensors: vec![],
        displays: devices::displays(),
        storage_devices: devices::storage_devices(),
    }
}
