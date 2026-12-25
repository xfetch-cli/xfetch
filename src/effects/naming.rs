use crate::config::config_dir;
use crate::effects::{
    CONFIG_DIR_NAME, DEFAULT_EFFECT_REPO, EFFECT_PREFIX, ENV_EFFECT_REPO, EXE_EXT,
};
use std::env;
use std::path::{Path, PathBuf};

pub fn default_effect_dir() -> PathBuf {
    config_dir().join(CONFIG_DIR_NAME).join("effects")
}

pub fn default_effect_repo() -> String {
    env::var(ENV_EFFECT_REPO).unwrap_or_else(|_| DEFAULT_EFFECT_REPO.to_string())
}

pub fn effect_binary_name(name: &str) -> String {
    if cfg!(target_os = "windows") {
        format!("{}{}{}", EFFECT_PREFIX, name, EXE_EXT)
    } else {
        format!("{}{}", EFFECT_PREFIX, name)
    }
}

/// Installed wasm artifact name: `xfetch-effect-<name>.wasm`.
///
/// Wasm names never carry the native `.exe` suffix on Windows.
pub fn effect_wasm_name(name: &str) -> String {
    format!("{}{}.wasm", EFFECT_PREFIX, name)
}

/// Sidecar manifest name next to the wasm artifact.
pub fn effect_manifest_name(name: &str) -> String {
    format!("{}{}.json", EFFECT_PREFIX, name)
}

pub(crate) fn extract_effect_name(path: &Path) -> Option<String> {
    let filename = path.file_name()?.to_str()?;
    let name = filename.strip_prefix(EFFECT_PREFIX)?;
    // Sidecar manifests are not effects.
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
