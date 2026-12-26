use sinf::hardware::HardwareRefreshKind;
use std::collections::HashSet;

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

pub(crate) fn refresh_kind(keys: &HashSet<String>) -> HardwareRefreshKind {
    let mut kind = HardwareRefreshKind::nothing();
    if keys.contains("firmware") {
        kind = kind.with_firmware();
    }
    if keys.contains("memory:hardware") {
        kind = kind.with_memory_devices();
    }
    if keys.contains("pci") {
        kind = kind.with_pci_devices();
    }
    if keys.contains("displays") {
        kind = kind.with_displays();
    }
    if keys.contains("disk:devices") {
        kind = kind.with_storage_devices();
    }
    if keys.contains("power_supplies") {
        kind = kind.with_power_supplies();
    }
    if keys.contains("sensors") {
        kind = kind.with_sensors();
    }
    kind
}
