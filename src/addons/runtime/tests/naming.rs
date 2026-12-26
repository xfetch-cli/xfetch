use super::super::operations::fallback_name_from_path;

#[test]
fn fallback_name_from_path_matches_historical_behavior() {
    assert_eq!(
        fallback_name_from_path("https://example.com/releases/foo.wasm?download=1").as_deref(),
        Some("foo")
    );
    assert_eq!(
        fallback_name_from_path("https://example.com/releases/foo.wasm#frag").as_deref(),
        Some("foo")
    );
    assert_eq!(
        fallback_name_from_path("/tmp/plain").as_deref(),
        Some("plain")
    );
    assert_eq!(fallback_name_from_path("/tmp/.wasm"), None);
    assert_eq!(fallback_name_from_path("foo.wasm").as_deref(), Some("foo"));
}

#[cfg(windows)]
#[test]
fn fallback_name_from_path_handles_windows_paths() {
    assert_eq!(
        fallback_name_from_path("C:\\work\\guests\\foo.wasm").as_deref(),
        Some("foo")
    );
    assert_eq!(
        fallback_name_from_path("C:\\work\\guests\\foo.WASM").as_deref(),
        Some("foo")
    );
    assert_eq!(
        fallback_name_from_path("\\\\?\\C:\\work\\guests\\foo.wasm").as_deref(),
        Some("foo")
    );
}
