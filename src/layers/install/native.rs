use std::fs;
use std::path::Path;
#[cfg(any(windows, target_os = "linux"))]
use std::path::PathBuf;

#[cfg(any(windows, target_os = "linux"))]
use crate::layers::layer_manifest_name;
use crate::layers::{default_layer_dir, layer_binary_name};

use super::cleanup::remove_wasm_runtime;

pub(super) fn install_native_file(
    path: &Path,
    name: &str,
    sha256: Option<&str>,
) -> Result<(), String> {
    let bytes =
        fs::read(path).map_err(|err| format!("Failed to read '{}': {err}", path.display()))?;
    if let Some(expected) = sha256 {
        crate::hash::verify_sha256(&bytes, expected)?;
    }
    let dest_dir = default_layer_dir();
    fs::create_dir_all(&dest_dir)
        .map_err(|err| format!("Failed to create layer directory: {err}"))?;
    let dest = dest_dir.join(layer_binary_name(name));
    crate::atomic_fs::copy_atomic(path, &dest)
        .map_err(|err| format!("Failed to copy layer binary: {err}"))?;
    remove_wasm_runtime(name);
    // A native layer file may ship next to its manifest (`xfetch-layer.json`,
    // `layer.json` or `<stem>.json`). Persist it as the sidecar so guest
    // runtime providers declared by the layer are discovered.
    #[cfg(any(windows, target_os = "linux"))]
    match find_sidecar_manifest(path) {
        Some(source) => {
            let manifest = fs::read(&source).map_err(|err| {
                format!(
                    "Failed to read layer manifest '{}': {err}",
                    source.display()
                )
            })?;
            serde_json::from_slice::<serde_json::Value>(&manifest)
                .map_err(|err| format!("Invalid layer manifest '{}': {err}", source.display()))?;
            let dest_manifest = dest_dir.join(layer_manifest_name(name));
            crate::atomic_fs::write_atomic(&dest_manifest, &manifest).map_err(|err| {
                format!(
                    "Failed to write layer manifest '{}': {err}",
                    dest_manifest.display()
                )
            })?;
        }
        None => {
            let _ = fs::remove_file(dest_dir.join(layer_manifest_name(name)));
        }
    }
    crate::runtime::info(format!(
        "Installed layer '{}' to {} (native executable, unsandboxed)",
        name,
        dest.display()
    ));
    Ok(())
}

#[cfg(any(windows, target_os = "linux"))]
pub(super) fn find_sidecar_manifest(path: &Path) -> Option<PathBuf> {
    let parent = path.parent()?;
    let mut candidates = vec![
        path.with_extension("json"),
        parent.join("xfetch-layer.json"),
        parent.join("layer.json"),
    ];
    candidates.dedup();
    candidates
        .into_iter()
        .find(|candidate| candidate.is_file() && candidate != path)
}
