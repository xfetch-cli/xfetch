use super::*;

// Windows detectors safe.
#[test]
fn test_windows_detectors_safe() {
    let windows = get_packages_breakdown();
    for (_, v) in &windows {
        assert!(v.contains('('));
    }
}

// Scoop filesystem count mirrors `installed_apps`: directories only, no
// `scoop` core entry, regular files ignored.
#[test]
fn test_count_app_dirs_skips_scoop_and_files() {
    let dir = std::env::temp_dir().join(format!("xfetch-scoop-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("apps").join("git")).unwrap();
    std::fs::create_dir_all(dir.join("apps").join("scoop")).unwrap();
    std::fs::create_dir_all(dir.join("apps").join("Scoop")).unwrap();
    std::fs::create_dir_all(dir.join("apps").join("ripgrep")).unwrap();
    std::fs::write(dir.join("apps").join("notes.txt"), b"x").unwrap();
    assert_eq!(count_app_dirs(&dir), 2);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_count_app_dirs_missing_root_is_zero() {
    let missing = std::env::temp_dir().join("xfetch-scoop-missing-root-xyz");
    assert_eq!(count_app_dirs(&missing), 0);
}
