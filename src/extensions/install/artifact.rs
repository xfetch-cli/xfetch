use crate::extensions::{default_extension_dir, extension_binary_name};
use std::fs;
use std::path::Path;

pub(super) fn install_built_extension(ext_name: &str, built_binary: &Path) -> Result<(), String> {
    let binary_name = extension_binary_name(ext_name);
    let dest_dir = default_extension_dir();
    fs::create_dir_all(&dest_dir)
        .map_err(|err| format!("Failed to create extension directory: {}", err))?;

    let dest_path = dest_dir.join(&binary_name);
    crate::atomic_fs::copy_atomic(built_binary, &dest_path)
        .map_err(|err| format!("Failed to copy extension binary: {}", err))?;
    crate::addons::model::AddonKind::Extension.remove_wasm_artifact(ext_name);

    crate::runtime::info(format!(
        "Installed extension '{}' to {} (native executable, unsandboxed)",
        ext_name,
        dest_path.display()
    ));
    Ok(())
}
