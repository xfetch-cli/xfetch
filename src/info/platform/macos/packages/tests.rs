use super::*;

// Macos detectors safe.
#[test]
fn test_macos_detectors_safe() {
    let macos = get_packages_breakdown();
    for (_, v) in &macos {
        assert!(v.contains('('));
    }
}
