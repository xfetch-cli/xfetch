use crate::plugins::{default_plugin_dir, plugin_binary_name};
use std::fs;
use std::path::Path;

pub(super) fn install_built_plugin(plugin_name: &str, built_binary: &Path) -> Result<(), String> {
    let binary_name = plugin_binary_name(plugin_name);
    let dest_dir = default_plugin_dir();
    fs::create_dir_all(&dest_dir)
        .map_err(|err| format!("Failed to create plugin directory: {}", err))?;

    let dest_path = dest_dir.join(&binary_name);
    crate::atomic_fs::copy_atomic(built_binary, &dest_path)
        .map_err(|err| format!("Failed to copy plugin binary: {}", err))?;
    crate::addons::model::AddonKind::Plugin.remove_wasm_artifact(plugin_name);

    crate::runtime::info(format!(
        "Installed plugin '{}' to {} (native executable, unsandboxed)",
        plugin_name,
        dest_path.display()
    ));
    Ok(())
}
