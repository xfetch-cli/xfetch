use std::fs;
use std::path::{Path, PathBuf};

use crate::layers::{LAYER_PREFIX, default_layer_dir, layer_binary_name};

use super::build::cargo_build_layer;
use super::cleanup::{remove_native_runtime, remove_wasm_artifact};
use super::manifest::copy_layer_manifest;

pub(super) fn resolve_local_layer_dir(path: &str) -> Result<PathBuf, String> {
    crate::install_support::find_local_source_dir(path, "layers")
        .ok_or_else(|| format!("Layer not found locally: '{path}'"))
}

pub(super) fn local_layer_name(directory: &Path) -> Result<String, String> {
    let canonical = fs::canonicalize(directory).unwrap_or_else(|_| directory.to_path_buf());
    canonical
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_string)
        .ok_or_else(|| "Invalid layer directory name".to_string())
}

pub(super) fn build_and_install_layer(
    directory: &Path,
    name: &str,
    sha256: Option<&str>,
) -> Result<(), String> {
    crate::install_support::validate_guest_name(name)?;

    if crate::install_support::install_guest_source(
        directory,
        "layer",
        name,
        sha256,
        &default_layer_dir(),
        LAYER_PREFIX,
    )? {
        remove_native_runtime(name);
        return Ok(());
    }

    if sha256.is_some() {
        return Err(format!(
            "Layer source '{}' is not a WebAssembly artifact; --sha256 cannot be \
             enforced. Remove --sha256 for a native layer install, or install a wasm \
             artifact.",
            directory.display()
        ));
    }

    let built = cargo_build_layer(directory, name)?;
    let binary_name = layer_binary_name(name);
    let dest_dir = default_layer_dir();
    fs::create_dir_all(&dest_dir)
        .map_err(|err| format!("Failed to create layer directory: {err}"))?;
    let dest = dest_dir.join(&binary_name);
    crate::atomic_fs::copy_atomic(&built, &dest)
        .map_err(|err| format!("Failed to copy layer binary: {err}"))?;
    remove_wasm_artifact(name);
    copy_layer_manifest(directory, name)?;
    crate::runtime::info(format!(
        "Installed layer '{name}' to {} (native executable, unsandboxed)",
        dest.display()
    ));
    Ok(())
}
