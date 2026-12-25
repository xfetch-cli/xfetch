use super::super::*;
use std::fs;

// Accepts plain guest names.
#[test]
fn accepts_plain_guest_names() {
    for name in ["weather", "wasm-matrix", "night_mode", "v1.2.3", "-leading"] {
        assert!(validate_guest_name(name).is_ok(), "rejected {}", name);
    }
}

// Rejects path traversal and separators.
#[test]
fn rejects_path_traversal_and_separators() {
    for name in [
        "", ".", "..", "../evil", "a/b", "a\\b", "a b", "a\0b", "café",
    ] {
        assert!(validate_guest_name(name).is_err(), "accepted {:?}", name);
    }
}

// Temp work dir is created under temp.
#[test]
fn temp_work_dir_is_created_under_temp() {
    let dir = temp_work_dir("xfetch-test-", "guest").expect("temp dir");
    assert!(dir.is_dir());
    assert!(dir.starts_with(std::env::temp_dir()));
    assert!(
        dir.file_name()
            .expect("name")
            .to_string_lossy()
            .contains("guest")
    );
    fs::remove_dir_all(&dir).expect("cleanup");
}

#[cfg(unix)]
// Temp work dir is owner only on unix.
#[test]
fn temp_work_dir_is_owner_only_on_unix() {
    use std::os::unix::fs::PermissionsExt;

    let dir = temp_work_dir("xfetch-test-", "guest-mode").expect("temp dir");
    let mode = fs::metadata(&dir).expect("metadata").permissions().mode();
    assert_eq!(
        mode & 0o077,
        0,
        "work dir must not be group/world-accessible"
    );
    assert_eq!(mode & 0o700, 0o700, "work dir must be owner-accessible");
    fs::remove_dir_all(&dir).expect("cleanup");
}

// Temp work dir rejects unsafe names.
#[test]
fn temp_work_dir_rejects_unsafe_names() {
    assert!(temp_work_dir("xfetch-test-", "../escape").is_err());
}
