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
