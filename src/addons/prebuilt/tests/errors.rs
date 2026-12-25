use super::super::all::is_transient_error;

// Transient prebuilt failures are retried, deterministic ones are not.
#[test]
fn classifies_transient_prebuilt_errors() {
    assert!(is_transient_error(
        "Failed to fetch 'https://example.com': HTTP 503"
    ));
    assert!(is_transient_error(
        "Failed to download 'https://example.com': timeout"
    ));
    assert!(!is_transient_error(
        "Refusing to install native plugin 'x': SHA-256 mismatch"
    ));
    assert!(!is_transient_error(
        "Invalid manifest 'https://example.com/x.json'"
    ));
}
