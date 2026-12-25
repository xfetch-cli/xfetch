use std::path::PathBuf;

pub(super) fn resolve_local_extension_dir(path: &str) -> Result<PathBuf, String> {
    crate::install_support::find_local_source_dir(path, "extensions")
        .ok_or_else(|| format!("Extension not found locally: '{}'", path))
}
