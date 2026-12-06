//! Android OS identification used by the logo catalog resolution.

use crate::info::platform::linux::os_release::parse_os_release;

/// `(ID, ID_LIKE)` for native Android. `/etc/os-release` is usually absent,
/// so the release version is read from `getprop` (falling back to
/// `/system/build.prop`) and the id becomes `android`.
pub fn detect_os_ids() -> (String, Vec<String>) {
    let content = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    let (id, id_like) = parse_os_release(&content);
    if id == "linux" {
        return android_os_ids();
    }
    (id, id_like)
}

/// Android logo ids. The logo catalog has no `android` category yet, so this
/// only feeds the version-specific candidate and falls back to the Linux
/// default logo.
fn android_os_ids() -> (String, Vec<String>) {
    let mut ids = Vec::new();
    if let Some(version) = android_release() {
        ids.push(format!("android-{version}"));
    }
    ("android".to_string(), ids)
}

/// Android release version (`ro.build.version.release`, e.g. `14`).
fn android_release() -> Option<String> {
    if let Ok(output) = std::process::Command::new("getprop")
        .arg("ro.build.version.release")
        .output()
        && output.status.success()
    {
        let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !version.is_empty() {
            return Some(version);
        }
    }
    let build_prop = std::fs::read_to_string("/system/build.prop").ok()?;
    build_prop.lines().find_map(|line| {
        line.strip_prefix("ro.build.version.release=")
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
    })
}
