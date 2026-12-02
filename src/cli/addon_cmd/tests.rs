use super::source::is_url;

// Detects urls.
#[test]
fn detects_urls() {
    assert!(is_url("https://example.com/a.wasm"));
    assert!(is_url("http://example.com/a.wasm"));
    assert!(!is_url("/tmp/a.wasm"));
}
