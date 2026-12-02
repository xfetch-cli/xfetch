use super::*;

// Get host name.
#[test]
fn test_get_host_name() {
    let host = get_host_name();
    assert!(!host.is_empty(), "host name should not be empty");
}

// Get battery info fallback.
#[test]
fn test_get_battery_info_fallback() {
    let battery = get_battery_info();
    assert!(battery.contains('%') || battery == "N/A");
}

// Get gpu not empty.
#[test]
fn test_get_gpu_not_empty() {
    let gpus = get_gpu_info();
    assert!(!gpus.is_empty(), "GPU list should not be empty");
}

// Get packages not empty.
#[test]
fn test_get_packages_not_empty() {
    let breakdown = get_packages_breakdown();
    let pkgs = packages_info_from_breakdown(&breakdown);
    assert!(!pkgs.is_empty(), "packages should not be empty");
}
