use super::*;

// Version comparison handles unknown versions.
#[test]
fn version_comparison_handles_unknown_versions() {
    assert!(version_newer(None, "1.0.0"));
    assert!(version_newer(Some("0.9.0"), "1.0.0"));
    assert!(!version_newer(Some("1.0.0"), "1.0.0"));
    assert!(version_newer(Some("custom"), "1.0.0"));
}

// Validate theme rejects icons.
#[test]
fn validate_theme_rejects_icons() {
    assert!(validate_theme("{\"layout\":\"section\"}").is_ok());
    assert!(validate_theme("{\"icons\":{}}").is_err());
}
