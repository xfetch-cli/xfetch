use std::path::PathBuf;

pub(super) fn resolve_local_plugin_dir(path: &str) -> Result<PathBuf, String> {
    crate::install_support::find_local_source_dir(path, "plugins")
        .ok_or_else(|| format!("Plugin not found locally: '{}'", path))
}
