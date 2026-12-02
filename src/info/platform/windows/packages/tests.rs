use super::*;

// Windows detectors safe.
#[test]
fn test_windows_detectors_safe() {
    let windows = get_packages_breakdown();
    for (_, v) in &windows {
        assert!(v.contains('('));
    }
}
