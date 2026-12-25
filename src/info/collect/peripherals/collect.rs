use std::collections::HashSet;

use super::super::snapshot::Snapshot;
use super::extra;
use super::hardware;
use super::model::Peripheral;
use super::query::{disk_value, network_value};

pub(crate) fn collect(
    needed: &HashSet<String>,
    snap: &Snapshot,
    hardware_needed: bool,
) -> Peripheral {
    let (disk_partitions, interface_links, neighbors) = extra::platform_extras(needed, snap);
    let hw = hardware::collect(needed, snap, hardware_needed);
    Peripheral {
        disk_partitions,
        interface_links,
        neighbors,
        power_supplies: hw.power_supplies,
        sensors: hw.sensors,
        firmware: hw.firmware,
        memory_hardware: hw.memory_hardware,
        pci_devices: hw.pci_devices,
        displays: hw.displays,
        storage_devices: hw.storage_devices,
        disk_health: disk_value(
            needed,
            "disk:health",
            snap.disks.as_ref(),
            super::query::get_disk_health,
        ),
        disk_io: disk_value(
            needed,
            "disk:io",
            snap.disks.as_ref(),
            super::query::get_disk_io,
        ),
        disk_inodes: disk_value(
            needed,
            "disk:inodes",
            snap.disks.as_ref(),
            super::query::get_disk_inodes,
        ),
        dns_servers: network_value(
            needed,
            "dns",
            snap.networks.as_ref(),
            super::query::get_dns_info,
        ),
        wifi: network_value(
            needed,
            "wifi",
            snap.networks.as_ref(),
            super::query::get_wifi_info,
        ),
    }
}
