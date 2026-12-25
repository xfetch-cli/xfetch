use std::collections::HashSet;

use crate::info::extra;

use super::super::snapshot::Snapshot;
use super::model::HardwareFields;

pub(super) fn collect(
    needed: &HashSet<String>,
    snap: &Snapshot,
    hardware_needed: bool,
) -> HardwareFields {
    let hardware_report = if hardware_needed {
        extra::hardware_inventory_probe(snap.hardware.as_ref(), needed)
    } else {
        Default::default()
    };
    HardwareFields {
        power_supplies: hardware_report.power_supplies,
        sensors: hardware_report.sensors,
        firmware: hardware_report.firmware,
        memory_hardware: hardware_report.memory_hardware,
        pci_devices: hardware_report.pci_devices,
        displays: hardware_report.displays,
        storage_devices: hardware_report.storage_devices,
    }
}
