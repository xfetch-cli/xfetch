/// Logo catalog category for the running OS (`--gen-config`).
pub fn logo_category() -> &'static str {
    #[cfg(target_os = "linux")]
    {
        "linux"
    }
    #[cfg(target_os = "macos")]
    {
        "macos"
    }
    #[cfg(target_os = "windows")]
    {
        "windows"
    }
}

/// `(ID, ID_LIKE)` for the running OS, used by the logo catalog resolution.
/// On Linux these come from `/etc/os-release` (lowercased); on macOS/Windows
/// the base id plus a version-specific candidate (e.g. `macos-ventura`,
/// `windows-11`) when the version can be mapped.
pub fn detect_os_ids() -> (String, Vec<String>) {
    #[cfg(target_os = "linux")]
    {
        super::linux::os_release::detect_os_ids()
    }
    #[cfg(target_os = "macos")]
    {
        super::macos::version::detect_os_ids()
    }
    #[cfg(target_os = "windows")]
    {
        let mut ids = Vec::new();
        if let Ok(v) = sinf::system::System::os_version()
            && let Some(specific) = super::windows::version::windows_version_id(&v)
        {
            ids.push(specific.to_string());
        }
        ("windows".to_string(), ids)
    }
}
