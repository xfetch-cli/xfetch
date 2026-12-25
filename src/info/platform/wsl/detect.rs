use std::path::Path;

/// WSL kernels announce themselves in `/proc/version` ("microsoft"),
/// regardless of the distro running inside.
pub fn is_wsl() -> bool {
    std::fs::read_to_string("/proc/version")
        .map(|v| v.to_lowercase().contains("microsoft"))
        .unwrap_or(false)
}

/// "WSL 1" or "WSL 2" from the kernel string; `None` when undeterminable.
pub(super) fn wsl_version() -> Option<&'static str> {
    let version = std::fs::read_to_string("/proc/version")
        .ok()?
        .to_lowercase();
    if version.contains("wsl2") || version.contains("microsoft-standard") {
        Some("WSL 2")
    } else if version.contains("microsoft") {
        Some("WSL 1")
    } else {
        None
    }
}

pub(super) fn wslg_present() -> bool {
    Path::new("/mnt/wslg").exists()
        || std::env::var_os("WAYLAND_DISPLAY")
            .map(|d| d.to_string_lossy().contains("wslg"))
            .unwrap_or(false)
}
