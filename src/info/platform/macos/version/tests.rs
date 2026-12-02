use super::*;

// Macos version id.
#[test]
fn test_macos_version_id() {
    assert_eq!(macos_version_id("15.0"), Some("macos-sequoia"));
    assert_eq!(macos_version_id("14.5"), Some("macos-sonoma"));
    assert_eq!(macos_version_id("13.2.1"), Some("macos-ventura"));
    assert_eq!(macos_version_id("12.7"), Some("macos-monterey"));
    assert_eq!(macos_version_id("11.6"), Some("macos-bigsur"));
    assert_eq!(macos_version_id("10.15.7"), Some("macos-catalina"));
    assert_eq!(macos_version_id("10.9"), Some("osx-mavericks"));
    // Prefixes must not be confused: 10.11 is El Capitan, not Big Sur.
    assert_eq!(macos_version_id("10.11.6"), Some("osx-elcapitan"));
    assert_eq!(macos_version_id("9.0"), None);
    assert_eq!(macos_version_id("26.0"), None);
}

// Macos detect base is macos.
#[test]
fn test_macos_detect_base_is_macos() {
    let (id, like) = detect_os_ids();
    assert_eq!(id, "macos");
    assert!(
        like.iter()
            .all(|l| l.starts_with("macos-") || l.starts_with("osx-"))
    );
}
