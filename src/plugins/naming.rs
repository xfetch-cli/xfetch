use crate::config::config_dir;
use crate::plugins::{
    CONFIG_DIR_NAME, DEFAULT_PLUGIN_REPO, ENV_PLUGIN_REPO, EXE_EXT, LEGACY_PLUGINS_DIR,
    PLUGIN_PREFIX,
};
use std::env;
use std::path::{Path, PathBuf};

pub fn default_plugin_dir() -> PathBuf {
    config_dir().join(CONFIG_DIR_NAME).join(LEGACY_PLUGINS_DIR)
}

pub fn default_plugin_repo() -> String {
    env::var(ENV_PLUGIN_REPO).unwrap_or_else(|_| DEFAULT_PLUGIN_REPO.to_string())
}

pub fn plugin_binary_name(plugin_name: &str) -> String {
    if cfg!(target_os = "windows") {
        format!("{}{}{}", PLUGIN_PREFIX, plugin_name, EXE_EXT)
    } else {
        format!("{}{}", PLUGIN_PREFIX, plugin_name)
    }
}

/// Installed wasm artifact name: `xfetch-plugin-<name>.wasm`.
///
/// Wasm names never carry the native `.exe` suffix on Windows: the installers
/// write `<prefix><name>.wasm` on every platform, and the runtime resolves the
/// same name.
pub fn plugin_wasm_name(plugin_name: &str) -> String {
    format!("{}{}.wasm", PLUGIN_PREFIX, plugin_name)
}

/// Sidecar manifest name next to the wasm artifact.
pub fn plugin_manifest_name(plugin_name: &str) -> String {
    format!("{}{}.json", PLUGIN_PREFIX, plugin_name)
}

pub(crate) fn extract_plugin_name(path: &Path) -> Option<String> {
    let filename = path.file_name()?.to_str()?;
    let name = filename.strip_prefix(PLUGIN_PREFIX)?;
    // Sidecar manifests are not plugins.
    if name.ends_with(".json") || name.ends_with(".bak") {
        return None;
    }
    if let Some(name) = name.strip_suffix(".wasm") {
        return Some(name.to_string());
    }
    if cfg!(target_os = "windows") {
        name.strip_suffix(EXE_EXT).map(|n| n.to_string())
    } else {
        Some(name.to_string())
    }
}
