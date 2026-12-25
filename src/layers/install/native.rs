use std::fs;
use std::path::Path;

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
    crate::runtime::info(format!(
        "Installed layer '{}' to {} (native executable, unsandboxed)",
        name,
        dest.display()
    ));
    Ok(())
}
