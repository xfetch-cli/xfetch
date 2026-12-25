use super::artifact::install_built_plugin;
use super::cargo::build_plugin_binary;
use crate::plugins::{CARGO_TOML, PLUGIN_PREFIX, default_plugin_dir};
use std::path::Path;

pub(crate) fn build_and_install_plugin(
    plugin_dir: &Path,
    name: &str,
    sha256: Option<&str>,
) -> Result<(), String> {
    let plugin_name = plugin_dir
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "Invalid plugin directory name".to_string())?;

    if crate::install_support::install_guest_source(
        plugin_dir,
        "plugin",
        plugin_name,
        sha256,
        &default_plugin_dir(),
        PLUGIN_PREFIX,
    )? {
        crate::addons::model::AddonKind::Plugin.remove_native_artifact(plugin_name);
        return Ok(());
    }
    if sha256.is_some() {
        return Err(format!(
            "Plugin source '{}' is not a WebAssembly artifact; --sha256 cannot be \
             enforced. Remove --sha256 for a native plugin install, or install a wasm \
             artifact.",
            plugin_dir.display()
        ));
    }

    if !plugin_dir.join(CARGO_TOML).exists() {
        let display = plugin_dir.display();
        if crate::install_support::has_path_separator(name) {
            return Err(format!("No Cargo.toml found in '{}'", display));
        }
        return Err(format!(
            "Plugin '{}' not found locally and could not be fetched remotely.\n\
             No Cargo.toml found in '{}'.\n\
             Try specifying a different path or check the plugin name.",
            name, display
        ));
    }

    let built_binary = build_plugin_binary(plugin_dir, plugin_name)?;
    install_built_plugin(plugin_name, &built_binary)
}
