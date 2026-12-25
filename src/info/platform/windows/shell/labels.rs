/// Shell executable names (without the `.exe` suffix) we can identify.
pub(super) const SHELL_NAMES: &[&str] = &[
    "cmd",
    "powershell",
    "pwsh",
    "bash",
    "sh",
    "zsh",
    "fish",
    "nu",
    "elvish",
    "xonsh",
    "ksh",
    "dash",
    "tcsh",
    "wsl",
];

/// Human-readable label for a shell process name.
pub(super) fn shell_label(name: &str) -> String {
    match name {
        "powershell" => "PowerShell".to_string(),
        "pwsh" => "pwsh".to_string(),
        other => other.to_string(),
    }
}
