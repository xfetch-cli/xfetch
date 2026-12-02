use super::*;
use std::path::{Path, PathBuf};

// Semver comparison handles versions and fallbacks.
#[test]
fn semver_comparison_handles_versions_and_fallbacks() {
    assert!(is_newer(Some("0.2.0"), Some("0.3.0")));
    assert!(!is_newer(Some("0.3.0"), Some("0.2.0")));
    assert!(!is_newer(Some("0.3.0"), Some("0.3.0")));
    assert!(is_newer(None, Some("0.3.0")));
    assert!(!is_newer(Some("0.3.0"), None));
    assert!(is_newer(Some("dev"), Some("release")));
}

// Backup path is next to the artifact.
#[test]
fn backup_path_is_next_to_the_artifact() {
    let path = Path::new("/tmp/xfetch-plugin-weather");
    assert_eq!(
        backup_path(path),
        PathBuf::from("/tmp/xfetch-plugin-weather.bak")
    );
}
