use super::*;

fn resolve(current: u32, entries: &[(u32, u32, &str)]) -> Option<String> {
    resolve_shell(current, |pid| {
        entries
            .iter()
            .find(|(entry_pid, _, _)| *entry_pid == pid)
            .map(|(_, parent_pid, name)| ProcessInfo {
                parent_pid: *parent_pid,
                name: name.to_string(),
            })
    })
}

// Shell label.
#[test]
fn test_shell_label() {
    assert_eq!(shell_label("powershell"), "PowerShell");
    assert_eq!(shell_label("pwsh"), "pwsh");
    assert_eq!(shell_label("cmd"), "cmd");
}

// Parent chain walk.
#[test]
fn test_resolve_shell_skips_terminal_hosts() {
    let entries = [
        (100, 50, "xfetch.exe"),
        (50, 40, "WindowsTerminal.exe"),
        (40, 30, "pwsh.exe"),
        (30, 1, "explorer.exe"),
    ];
    assert_eq!(resolve(100, &entries), Some("pwsh".to_string()));
}

#[test]
fn test_resolve_shell_maps_powershell_and_cmd() {
    let entries = [
        (100, 40, "xfetch.exe"),
        (40, 30, "powershell.exe"),
        (30, 1, "explorer.exe"),
    ];
    assert_eq!(resolve(100, &entries), Some("PowerShell".to_string()));
    let cmd = [(100, 40, "xfetch.exe"), (40, 1, "CMD.EXE")];
    assert_eq!(resolve(100, &cmd), Some("cmd".to_string()));
}

#[test]
fn test_resolve_shell_stops_at_explorer_or_missing_parent() {
    let explorer = [(100, 1, "xfetch.exe"), (1, 0, "explorer.exe")];
    assert_eq!(resolve(100, &explorer), None);
    assert_eq!(resolve(100, &[]), None);
    let orphan = [(100, 999, "xfetch.exe")];
    assert_eq!(resolve(100, &orphan), None);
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
