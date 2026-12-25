use super::super::*;

// Mem fields.
#[test]
fn test_mem_fields() {
    let f = mem_fields("2.27 GiB / 7.74 GiB (29%)");
    assert_eq!(f.get("used").unwrap(), "2.27 GiB");
    assert_eq!(f.get("total").unwrap(), "7.74 GiB");
    assert_eq!(f.get("percent").unwrap(), "29");
    assert_eq!(mem_fields("0 B / 0 B (0%)").get("percent").unwrap(), "0");
    assert!(mem_fields("Unknown").is_empty());
}

// Disk fields.
#[test]
fn test_disk_fields() {
    let f = disk_fields("0.00 GiB / 3.87 GiB (0%) - overlay");
    assert_eq!(f.get("used").unwrap(), "0.00 GiB");
    assert_eq!(f.get("total").unwrap(), "3.87 GiB");
    assert_eq!(f.get("percent").unwrap(), "0");
    assert_eq!(f.get("fs").unwrap(), "overlay");

    let f = disk_fields("1.00 GiB / 2.00 GiB (50%)");
    assert_eq!(f.get("percent").unwrap(), "50");
    assert!(!f.contains_key("fs"));
}

// Os fields plain.
#[test]
fn test_os_fields_plain() {
    let f = os_fields("Ubuntu 24.04 x86_64");
    assert_eq!(f.get("distro").unwrap(), "Ubuntu");
    assert_eq!(f.get("version").unwrap(), "24.04");
    assert_eq!(f.get("arch").unwrap(), "x86_64");
    assert!(!f.contains_key("wsl"));
}

// Os fields wsl.
#[test]
fn test_os_fields_wsl() {
    let f = os_fields("Ubuntu 24.04 x86_64 (WSL)");
    assert_eq!(f.get("wsl").unwrap(), "WSL");
    let f = os_fields("Ubuntu 24.04 x86_64 (WSL 2, WSLg)");
    assert_eq!(f.get("wsl").unwrap(), "WSL 2, WSLg");
}

// Os fields no version.
#[test]
fn test_os_fields_no_version() {
    let f = os_fields("Arch Linux x86_64");
    assert_eq!(f.get("distro").unwrap(), "Arch Linux");
    assert_eq!(f.get("arch").unwrap(), "x86_64");
    assert!(!f.contains_key("version"));

    let f = os_fields("macOS 15.1 arm64");
    assert_eq!(f.get("distro").unwrap(), "macOS");
    assert_eq!(f.get("version").unwrap(), "15.1");
    assert_eq!(f.get("arch").unwrap(), "arm64");
}
