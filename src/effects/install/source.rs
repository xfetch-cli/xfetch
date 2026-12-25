use std::path::PathBuf;

pub(super) fn resolve_local_effect_dir(path: &str) -> Result<PathBuf, String> {
    crate::install_support::find_local_source_dir(path, "effects")
        .ok_or_else(|| format!("Effect not found locally: '{}'", path))
}
