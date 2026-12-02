use super::*;

// Linux detectors safe.
#[test]
fn test_linux_detectors_safe() {
    let linux = get_packages_breakdown();
    for (_, v) in &linux {
        assert!(v.contains('('));
    }
}

// Snapd socket precheck skips snap.
#[test]
fn test_snapd_socket_precheck_skips_snap() {
    let checks: Vec<PackageCheck> = CHECKS
        .iter()
        .filter(|check| check.binary != SNAP_CMD || snapd_running())
        .cloned()
        .collect();
    assert!(
        !checks.iter().any(|check| check.binary == SNAP_CMD)
            || std::path::Path::new("/run/snapd.socket").exists()
    );
}

// Count lines with prefix.
#[test]
fn test_count_lines_with_prefix() {
    let dir = std::env::temp_dir().join(format!("xfetch_test_lines_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("status");
    std::fs::write(
        &file,
        "Package: a\nStatus: install ok installed\n\nPackage: b\n",
    )
    .unwrap();
    assert_eq!(
        count_lines_with_prefix(file.to_str().unwrap(), "Package:"),
        Some(2)
    );
    assert_eq!(
        count_lines_with_prefix(file.to_str().unwrap(), "Status:"),
        Some(1)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// Count dirs.
#[test]
fn test_count_dirs() {
    let dir = std::env::temp_dir().join(format!("xfetch_test_dirs_{}", std::process::id()));
    std::fs::create_dir_all(dir.join("pkg1")).unwrap();
    std::fs::create_dir_all(dir.join("pkg2")).unwrap();
    std::fs::write(dir.join("db.lck"), "").unwrap();
    assert_eq!(count_dirs(dir.to_str().unwrap()), Some(2));
    let _ = std::fs::remove_dir_all(&dir);
}

// Db counts preserve check order.
#[test]
fn test_db_counts_preserve_check_order() {
    let db_counts: Vec<(&str, usize)> = vec![(DPKG_CMD, 716), (APK_CMD, 42)];
    let output: Vec<String> = CHECKS
        .iter()
        .filter_map(|check| {
            db_counts
                .iter()
                .find(|(c, _)| *c == check.label)
                .map(|(_, n)| format_package_count(*n, check.label))
        })
        .collect();
    assert!(output[0].contains("dpkg"), "dpkg must come first");
    assert!(output[1].contains("apk"), "apk must come second");
}
