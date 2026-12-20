//! Hardware inventory summaries built from one `Hardware` snapshot.

mod displays;
mod firmware;
mod memory;
mod pci;
mod storage;

use sinf::hardware::Hardware;
use std::collections::HashSet;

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

pub(crate) fn probe(hardware: Option<&Hardware>, keys: &HashSet<String>) -> HardwareReport {
    let Some(hardware) = hardware else {
        return HardwareReport {
            firmware: requested_or_empty(keys, "firmware"),
            memory_hardware: requested_or_empty(keys, "memory:hardware"),
            pci_devices: requested_or_empty(keys, "pci"),
            displays: requested_or_empty(keys, "displays"),
            storage_devices: requested_or_empty(keys, "disk:devices"),
            power_supplies: requested_or_empty(keys, "power_supplies"),
            sensors: requested_or_empty(keys, "sensors"),
        };
    };
    HardwareReport {
        firmware: if keys.contains("firmware") {
            firmware::format(hardware)
        } else {
            String::new()
        },
        memory_hardware: if keys.contains("memory:hardware") {
            memory::format(&hardware.memory_devices)
        } else {
            String::new()
        },
        pci_devices: if keys.contains("pci") {
            pci::format(&hardware.pci_devices)
        } else {
            String::new()
        },
        displays: if keys.contains("displays") {
            displays::format(&hardware.displays)
        } else {
            String::new()
        },
        storage_devices: if keys.contains("disk:devices") {
            storage::format(&hardware.storage_devices)
        } else {
            String::new()
        },
        power_supplies: if keys.contains("power_supplies") {
            super::power::format_supplies(&hardware.power_supplies)
        } else {
            String::new()
        },
        sensors: if keys.contains("sensors") {
            super::sensors::format_sensors(&hardware.sensors)
        } else {
            String::new()
        },
    }
}

fn requested_or_empty(keys: &HashSet<String>, key: &str) -> String {
    if keys.contains(key) {
        "N/A".to_string()
    } else {
        String::new()
    }
}

pub(crate) fn needed(keys: &HashSet<String>) -> bool {
    [
        "firmware",
        "memory:hardware",
        "pci",
        "displays",
        "disk:devices",
        "power_supplies",
        "sensors",
    ]
    .iter()
    .any(|key| keys.contains(*key))
}

#[cfg(test)]
mod tests;
