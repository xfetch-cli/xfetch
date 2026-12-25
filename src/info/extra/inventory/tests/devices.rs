use sinf::hardware::{Display, MemoryDevice, PciDevice, StorageDevice};
use std::path::PathBuf;

pub(super) fn memory_devices() -> Vec<MemoryDevice> {
    vec![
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
    ]
}

pub(super) fn pci_devices() -> Vec<PciDevice> {
    vec![PciDevice {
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
    }]
}

pub(super) fn displays() -> Vec<Display> {
    vec![Display {
        name: "DP-1".to_string(),
        manufacturer: Some("DEL".to_string()),
        product_code: None,
        serial: Some(123),
        week: Some(5),
        year: Some(2025),
        width_mm: Some(600),
        height_mm: Some(340),
        model: Some("Dell U2720Q".to_string()),
    }]
}

pub(super) fn storage_devices() -> Vec<StorageDevice> {
    vec![StorageDevice {
        name: "nvme0n1".to_string(),
        path: PathBuf::from("/dev/nvme0n1"),
        model: Some("FastDisk".to_string()),
        serial: Some("secret".to_string()),
        firmware: Some("FW1".to_string()),
        vendor: Some("Maker".to_string()),
        size_bytes: 1024 * 1024 * 1024 * 1024,
        removable: false,
        rotational: false,
    }]
}
