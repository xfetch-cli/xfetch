use super::*;

// Expand path home.
#[test]
//verify that the expand_path function correctly expands the tilde to the home directory
fn test_expand_path_home() {
    let path = expand_path("~/tests");
    let path_str = path.to_string_lossy();
    // Verify that the tilde was expanded correctly to an absolute path
    assert!(!path_str.starts_with('~'));
    assert!(path.is_absolute());
}

// Security path traversal and null byte.
#[test]
//verify that the expand_path function returns the same path if it does not start with a tilde
fn test_security_path_traversal_and_null_byte() {
    // Cybersec: Injection test for nulled bytes and path traversal
    // Rust is memory safe, but we validate that the function returns the path
    // without panicking or corrupting it when receiving malicious input.
    let malicius_input = "../../../etc/passwd\0malicious_file.png";
    let path = expand_path(malicius_input);
    let path_str = path.to_string_lossy();

    assert!(path_str.contains("../../../etc/passwd"));
    assert!(path_str.contains('\0'));
}

// Get default ascii not empty.
#[test]
//verify that the default ASCII logo is generated correctly
fn test_get_default_ascii_not_empty() {
    let ascii = get_default_ascii();
    assert!(!ascii.is_empty());
    assert!(ascii.contains("linux"));
}
//verify that a normal path is returned unchanged
// Expand path normal.
#[test]
fn test_expand_path_normal() {
    let path = expand_path("/usr/bin/custom_logo.png");
    assert_eq!(path.to_string_lossy(), "/usr/bin/custom_logo.png");
}
