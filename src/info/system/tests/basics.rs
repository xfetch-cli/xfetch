use super::super::*;

// Get os info.
#[test]
fn test_get_os_info() {
    let os = get_os_info();
    assert!(!os.is_empty(), "OS info should not be empty");
}

// Get kernel info.
#[test]
fn test_get_kernel_info() {
    let kernel = get_kernel_info();
    assert!(!kernel.is_empty(), "kernel info should not be empty");
}

// Get uptime info.
#[test]
fn test_get_uptime_info() {
    let uptime = get_uptime_info();
    assert!(
        uptime.contains("hour") || uptime.contains("min"),
        "uptime '{}' should contain hour or min",
        uptime
    );
}
