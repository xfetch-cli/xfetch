use super::super::*;
use super::fixture::{keys, sample_hardware};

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
