use std::path::Path;

/// Installs a guest source directory when it declares an artifact, URL or
/// build. Returns `false` for native crates so the caller can fall back to the
/// cargo flow.
pub fn install_guest_source(
    dir: &Path,
    label: &str,
    name: &str,
    sha256: Option<&str>,
    dest_dir: &Path,
    prefix: &str,
) -> Result<bool, String> {
    crate::addons::runtime::install_source(dir, label, name, sha256, dest_dir, prefix)
}
