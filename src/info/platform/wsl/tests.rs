use super::*;

// Is wsl consistent with proc version.
#[test]
fn test_is_wsl_consistent_with_proc_version() {
    let from_proc = std::fs::read_to_string("/proc/version")
        .map(|v| v.to_lowercase().contains("microsoft"))
        .unwrap_or(false);
    assert_eq!(is_wsl(), from_proc);
}

// Decorate os off is noop.
#[test]
fn test_decorate_os_off_is_noop() {
    let base = "Ubuntu 24.04 x86_64".to_string();
    assert_eq!(decorate_os(base.clone(), Some("off")), base);
}

// Decorate os invalid style falls back to minimal.
#[test]
fn test_decorate_os_invalid_style_falls_back_to_minimal() {
    assert!(matches!(
        WslStyle::from_config(Some("bogus")),
        WslStyle::Minimal
    ));
    assert!(matches!(WslStyle::from_config(None), WslStyle::Minimal));
}

// Decorate os not wsl is noop.
#[test]
fn test_decorate_os_not_wsl_is_noop() {
    if !is_wsl() {
        assert_eq!(
            decorate_os("Arch Linux".to_string(), Some("minimal")),
            "Arch Linux"
        );
    }
}
