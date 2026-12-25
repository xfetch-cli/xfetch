#[cfg(unix)]
use super::super::precheck::{binary_reachable, is_windows_mount};
#[cfg(unix)]
use std::path::Path;

#[cfg(unix)]
// Is windows mount.
#[test]
fn test_is_windows_mount() {
    assert!(is_windows_mount(Path::new("/mnt/c/Users")));
    assert!(is_windows_mount(Path::new("/mnt/d")));
    assert!(!is_windows_mount(Path::new("/mnt/data")));
    assert!(!is_windows_mount(Path::new("/usr/bin")));
    assert!(!is_windows_mount(Path::new("/")));
}

#[cfg(unix)]
// Binary reachable.
#[test]
fn test_binary_reachable() {
    assert!(binary_reachable("sh"), "sh should be reachable");
    assert!(
        !binary_reachable("definitely_not_a_binary_xyz_123"),
        "missing binaries should fail the pre-check"
    );
}
