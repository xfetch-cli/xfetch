use super::store::{expand_path, format_utc};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use std::path::PathBuf;

// Format utc matches a known timestamp.
#[test]
fn format_utc_matches_a_known_timestamp() {
    assert_eq!(format_utc(0), "1970-01-01T00:00:00Z");
    assert_eq!(format_utc(1_600_000_000), "2020-09-13T12:26:40Z");
}

// Expand path handles home and relative paths.
#[test]
fn expand_path_handles_home_and_relative_paths() {
    assert!(expand_path("~/x").is_absolute());
    assert_eq!(expand_path("relative"), PathBuf::from("relative"));
}

// Text and binary files roundtrip through base64.
#[test]
fn text_and_binary_files_roundtrip_through_base64() {
    let original = b"\x00\x01hello";
    let encoded = BASE64.encode(original);
    assert_eq!(BASE64.decode(encoded).unwrap(), original);
}
