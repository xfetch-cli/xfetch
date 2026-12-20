use super::*;
use sinf::hardware::{
    Bios, Board, Chassis, Display, Hardware, MemoryDevice, PciDevice, StorageDevice,
};
use std::collections::HashSet;
use std::path::PathBuf;

fn keys(values: &[&str]) -> HashSet<String> {
    values.iter().map(|value| (*value).to_string()).collect()
}

fn sample_hardware() -> Hardware {
    Hardware {
        bios: Some(Bios {
            vendor: Some("Acme".to_string()),
            version: Some("1.2".to_string()),
            release_date: Some("2026-01-02".to_string()),
        }),
        board: Some(Board {
            vendor: Some("Acme".to_string()),
            name: Some("BoardX".to_string()),
            version: Some("rev1".to_string()),
            serial: Some("secret".to_string()),
            asset_tag: None,
        }),
        chassis: Some(Chassis {
            vendor: Some("Acme".to_string()),
            kind: Some("Laptop".to_string()),
            serial: Some("secret".to_string()),
            asset_tag: None,
        }),
        memory_devices: vec![
            MemoryDevice {
                locator: Some("DIMM0".to_string()),
                bank: None,
                is_populated: true,
                size_bytes: Some(16 * 1024 * 1024 * 1024),
                speed_mts: Some(3200),
                configured_speed_mts: Some(3200),
                memory_type: Some("DDR4".to_string()),
                form_factor: Some("SODIMM".to_string()),
                manufacturer: Some("Maker".to_string()),
                serial: Some("secret".to_string()),
                part_number: Some("PN123".to_string()),
            },
            MemoryDevice {
                locator: Some("DIMM1".to_string()),
                bank: None,
                is_populated: false,
                size_bytes: None,
                speed_mts: None,
                configured_speed_mts: None,
                memory_type: None,
                form_factor: None,
                manufacturer: None,
                serial: None,
                part_number: None,
            },
        ],
        network_devices: vec![],
        pci_devices: vec![PciDevice {
            address: "0000:00:02.0".to_string(),
            vendor_id: 0x8086,
            device_id: 0x1234,
            class: 0x030000,
            subsystem_vendor_id: 0,
            subsystem_device_id: 0,
            revision: 1,
            driver: Some("i915".to_string()),
            current_link_speed_gtps: Some(8.0),
            current_link_width: Some(4),
            max_link_speed_gtps: Some(16.0),
            max_link_width: Some(16),
            numa_node: Some(0),
            iommu_group: Some(5),
        }],
        usb_devices: vec![],
        batteries: vec![],
        power_supplies: vec![],
        sensors: vec![],
        displays: vec![Display {
            name: "DP-1".to_string(),
            manufacturer: Some("DEL".to_string()),
            product_code: None,
            serial: Some(123),
            week: Some(5),
            year: Some(2025),
            width_mm: Some(600),
            height_mm: Some(340),
            model: Some("Dell U2720Q".to_string()),
        }],
        storage_devices: vec![StorageDevice {
            name: "nvme0n1".to_string(),
            path: PathBuf::from("/dev/nvme0n1"),
            model: Some("FastDisk".to_string()),
            serial: Some("secret".to_string()),
            firmware: Some("FW1".to_string()),
            vendor: Some("Maker".to_string()),
            size_bytes: 1024 * 1024 * 1024 * 1024,
            removable: false,
            rotational: false,
        }],
    }
}

#[test]
fn formats_firmware_memory_pci_displays_storage() {
    let hardware = sample_hardware();
    let report = probe(
        Some(&hardware),
        &keys(&[
            "firmware",
            "memory:hardware",
            "pci",
            "displays",
            "disk:devices",
        ]),
    );
    assert_eq!(
        report.firmware,
        "BIOS Acme 1.2 2026-01-02 · board Acme BoardX rev1 · chassis Acme Laptop"
    );
    assert!(report.memory_hardware.contains("1/2 slots populated"));
    assert!(
        report
            .memory_hardware
            .contains("DIMM0 16.00 GiB DDR4 3200 MT/s SODIMM")
    );
    assert!(report.memory_hardware.contains("Maker PN123"));
    assert!(!report.memory_hardware.contains("secret"));
    assert!(report.pci_devices.contains("0000:00:02.0 [8086:1234]"));
    assert!(report.pci_devices.contains("driver i915"));
    assert!(report.pci_devices.contains("PCIe 8.0 GT/s x4"));
    assert!(report.pci_devices.contains("numa 0 iommu 5"));
    assert!(report.displays.contains("DP-1 Dell U2720Q DEL"));
    assert!(report.displays.contains("2025 W05"));
    assert!(report.storage_devices.contains("nvme0n1 1.00 TiB"));
    assert!(report.storage_devices.contains("FastDisk"));
    assert!(report.storage_devices.contains("ssd"));
}

#[test]
fn requested_hardware_keys_without_snapshot_report_not_available() {
    let report = probe(None, &keys(&["firmware", "pci"]));
    assert_eq!(report.firmware, "N/A");
    assert_eq!(report.pci_devices, "N/A");
    assert!(report.sensors.is_empty());
}
