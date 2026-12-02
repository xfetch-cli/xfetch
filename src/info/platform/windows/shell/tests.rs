use super::*;

// Shell label.
#[test]
fn test_shell_label() {
    assert_eq!(shell_label("powershell"), "PowerShell");
    assert_eq!(shell_label("pwsh"), "pwsh");
    assert_eq!(shell_label("cmd"), "cmd");
}

// Detect shell returns known name.
#[test]
fn test_detect_shell_returns_known_name() {
    // `cargo test` runs from a shell, so the parent chain must resolve
    // to a known shell name (or None when launched by a non-shell host);
    // it must never panic or hang.
    if let Some(shell) = detect_shell_name() {
        assert!(SHELL_NAMES.contains(&shell.to_lowercase().as_str()));
    }
}
