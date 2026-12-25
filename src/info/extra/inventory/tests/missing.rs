use super::super::*;
use super::fixture::keys;

#[test]
fn requested_hardware_keys_without_snapshot_report_not_available() {
    let report = probe(None, &keys(&["firmware", "pci"]));
    assert_eq!(report.firmware, "N/A");
    assert_eq!(report.pci_devices, "N/A");
    assert!(report.sensors.is_empty());
}
