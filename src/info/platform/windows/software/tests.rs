use super::*;

// Windows desktop is explorer.
#[test]
fn test_windows_desktop_is_explorer() {
    assert_eq!(get_desktop_info(), "Explorer");
}

// Windows shell not empty.
#[test]
fn test_windows_shell_not_empty() {
    assert!(!get_shell_info().is_empty());
}
