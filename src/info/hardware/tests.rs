use super::*;

// Get memory info.
#[test]
fn test_get_memory_info() {
    let sys = System::new_all().expect("system information");
    let mem = get_memory_info(&sys);
    assert!(mem.contains("GiB"), "memory should show GiB");
}

#[cfg(all(target_os = "linux", feature = "sinf-memory"))]
#[test]
fn sinf_memory_uses_bytes_and_reports_the_same_total_as_sysinfo() {
    let (total, used) = sinf_memory_bytes().expect("Linux RAM information from sinf");
    let mut sys = System::new().expect("system information from sysinfo");
    sys.refresh_memory();

    assert_eq!(total, sys.total_memory());
    // Available RAM can change between probes, so only compare its bounds.
    assert!(used <= total);
    assert_eq!(
        format_memory(8 * 1024_u64.pow(3), 2 * 1024_u64.pow(3)),
        "2.00 GiB / 8.00 GiB (25%)"
    );
}

// Get swap info.
#[test]
fn test_get_swap_info() {
    let sys = System::new_all().expect("system information");
    let swap = get_swap_info(&sys);
    assert!(swap.contains("GiB") || swap == "0 B / 0 B (0%)");
}
