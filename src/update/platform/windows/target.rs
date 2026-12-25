/// Release target for the Windows build.
///
/// The release workflow publishes the MSVC archive. A GNU-built local binary
/// can still consume it when the user explicitly asks for a prebuilt update.
pub(crate) fn release_target() -> Option<&'static str> {
    if cfg!(target_arch = "x86_64") {
        Some("x86_64-pc-windows-msvc")
    } else {
        None
    }
}

/// Executable name inside the archive and on disk.
pub(crate) const fn binary_name() -> &'static str {
    "xfetch.exe"
}
