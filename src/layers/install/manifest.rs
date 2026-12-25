use std::fs;
use std::path::{Path, PathBuf};

use crate::layers::{default_layer_dir, layer_manifest_name};

/// Persists a layer manifest sidecar next to the installed native binary when
/// the source directory ships `xfetch-layer.json` or `layer.json`. Without a
/// source manifest, any stale sidecar from a previous install is removed.
pub(super) fn copy_layer_manifest(directory: &Path, name: &str) -> Result<(), String> {
    let Some(source) = find_layer_manifest(directory) else {
        let _ = fs::remove_file(default_layer_dir().join(layer_manifest_name(name)));
        return Ok(());
    };
    let bytes = fs::read(&source).map_err(|err| {
        format!(
            "Failed to read layer manifest '{}': {err}",
            source.display()
        )
    })?;
    serde_json::from_slice::<serde_json::Value>(&bytes)
        .map_err(|err| format!("Invalid layer manifest '{}': {err}", source.display()))?;
    let dest = default_layer_dir().join(layer_manifest_name(name));
    crate::atomic_fs::write_atomic(&dest, &bytes)
        .map_err(|err| format!("Failed to write layer manifest '{}': {err}", dest.display()))?;
    Ok(())
}

fn find_layer_manifest(directory: &Path) -> Option<PathBuf> {
    ["xfetch-layer.json", "layer.json"]
        .into_iter()
        .map(|manifest_name| directory.join(manifest_name))
        .find(|path| path.is_file())
}
