use super::*;

// Windows version id.
#[test]
fn test_windows_version_id() {
    assert_eq!(windows_version_id("10.0.19045"), Some("windows-10"));
    assert_eq!(windows_version_id("10.0.26100"), Some("windows-11"));
    assert_eq!(windows_version_id("10.0.22000"), Some("windows-11"));
    assert_eq!(windows_version_id("11.0.22631"), Some("windows-11"));
    assert_eq!(windows_version_id("6.3.9600"), Some("windows-8-1"));
    assert_eq!(windows_version_id("6.2.9200"), Some("windows-8"));
    assert_eq!(windows_version_id("6.1.7601"), Some("windows-7"));
    assert_eq!(windows_version_id("6.0.6002"), None);
    // Build numbers must not be confused with major versions.
    assert_eq!(windows_version_id("10.0.17763"), Some("windows-10"));
    assert_eq!(windows_version_id("10.0.20348"), Some("windows-10"));
}
