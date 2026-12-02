use super::*;

// Macos desktop is aqua.
#[test]
fn test_macos_desktop_is_aqua() {
    assert_eq!(get_desktop_info(), "Aqua");
}

// Macos shell not empty.
#[test]
fn test_macos_shell_not_empty() {
    assert!(!get_shell_info().is_empty());
}
