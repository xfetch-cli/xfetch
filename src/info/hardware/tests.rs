use super::*;

// Get memory info.
#[test]
fn test_get_memory_info() {
    let sys = System::new_all().expect("system information");
    let mem = get_memory_info(&sys);
    assert!(mem.contains("GiB"), "memory should show GiB");
}

// Get swap info.
#[test]
fn test_get_swap_info() {
    let sys = System::new_all().expect("system information");
    let swap = get_swap_info(&sys);
    assert!(swap.contains("GiB") || swap == "0 B / 0 B (0%)");
}

// Disk health formats only the fields present.
#[test]
fn test_format_disk_health() {
    let health = DiskHealth {
        healthy: Some(true),
        temperature_celsius: Some(38.5),
        wear_level_percent: Some(2.0),
        power_on_hours: Some(1200),
        ..DiskHealth::default()
    };
    assert_eq!(
        format_disk_health(&health),
        "Healthy · 38.5 °C · 2% wear · 1200 h"
    );

    let empty = DiskHealth::default();
    assert_eq!(format_disk_health(&empty), "N/A");
    let unhealthy = DiskHealth {
        healthy: Some(false),
        ..DiskHealth::default()
    };
    assert_eq!(format_disk_health(&unhealthy), "Unhealthy");
}

// Disk io formats both counters.
#[test]
fn test_format_disk_io() {
    let io = DiskIo {
        read_bytes: 1024 * 1024 * 1024,
        write_bytes: 512 * 1024 * 1024,
        ..DiskIo::default()
    };
    assert_eq!(format_disk_io(&io), "1.00 GiB read / 0.50 GiB written");
}

// Inode usage formats used/total and percent.
#[test]
fn test_format_inodes() {
    let usage = InodeUsage {
        total: 1_000_000,
        free: 900_000,
        used: 100_000,
    };
    assert_eq!(format_inodes(&usage), "100.0k / 1.0M (10%)");

    let empty = InodeUsage::default();
    assert_eq!(format_inodes(&empty), "0 / 0 (0%)");
}

// Counts use k/M/B suffixes.
#[test]
fn test_format_count() {
    assert_eq!(format_count(999), "999");
    assert_eq!(format_count(1_500), "1.5k");
    assert_eq!(format_count(2_500_000), "2.5M");
    assert_eq!(format_count(3_000_000_000), "3.0B");
}
