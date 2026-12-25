use crate::config::config_dir;
use crate::extensions::{EXE_EXT, EXTENSION_PREFIX};
use std::path::{Path, PathBuf};

pub fn default_extension_dir() -> PathBuf {
    config_dir().join("xfetch").join("extensions")
}

pub fn extension_binary_name(name: &str) -> String {
    if cfg!(target_os = "windows") {
        format!("{}{}{}", EXTENSION_PREFIX, name, EXE_EXT)
    } else {
        format!("{}{}", EXTENSION_PREFIX, name)
    }
}

/// Installed wasm artifact name: `xfetch-extension-<name>.wasm`.
///
/// Wasm names never carry the native `.exe` suffix on Windows.
pub fn extension_wasm_name(name: &str) -> String {
    format!("{}{}.wasm", EXTENSION_PREFIX, name)
}

/// Sidecar manifest name next to the wasm artifact.
pub fn extension_manifest_name(name: &str) -> String {
    format!("{}{}.json", EXTENSION_PREFIX, name)
}

pub(crate) fn extract_extension_name(path: &Path) -> Option<String> {
    let filename = path.file_name()?.to_str()?;
    let name = filename.strip_prefix(EXTENSION_PREFIX)?;
    // Sidecar manifests are not extensions.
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
