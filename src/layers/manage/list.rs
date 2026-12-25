use std::fs;
use std::path::{Path, PathBuf};

use crate::layers::{LAYER_PREFIX, default_layer_dir};

pub fn list_layers() -> Result<Vec<(String, PathBuf)>, String> {
    let mut layers = Vec::new();
    let directory = default_layer_dir();
    if directory.is_dir() {
        let entries = fs::read_dir(&directory)
            .map_err(|err| format!("Failed to read layers directory: {err}"))?;
        for entry in entries {
            let entry = entry.map_err(|err| format!("Failed to read entry: {err}"))?;
            let path = entry.path();
            if let Some(name) = extract_layer_name(&path) {
                layers.push((name, path));
            }
        }
    }
    layers.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(layers)
}

fn extract_layer_name(path: &Path) -> Option<String> {
    let filename = path.file_name()?.to_str()?;
    let name = filename.strip_prefix(LAYER_PREFIX)?;
    if name.ends_with(".json") || name.ends_with(".bak") {
        return None;
    }
    if let Some(name) = name.strip_suffix(".wasm") {
        return Some(name.to_string());
    }
    if cfg!(target_os = "windows") {
        name.strip_suffix(".exe").map(str::to_string)
    } else {
        Some(name.to_string())
    }
}
