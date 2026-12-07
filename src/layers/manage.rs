use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::addons::model::AddonKind;
use crate::layers::runner::{self, LayerDescription};
use crate::layers::{
    LAYER_PREFIX, default_layer_dir, layer_binary_name, layer_manifest_name, layer_wasm_name,
};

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

pub fn remove_layer(name: &str) -> Result<(), String> {
    crate::install_support::validate_guest_name(name)?;
    let kind = AddonKind::Layer;
    let directory = default_layer_dir();
    let native = directory.join(layer_binary_name(name));
    let wasm = directory.join(layer_wasm_name(name));
    let manifest = directory.join(layer_manifest_name(name));
    let receipt = kind.receipt_path(name);
    let candidates = [
        native.clone(),
        wasm.clone(),
        manifest.clone(),
        receipt.clone(),
        kind.backup_path(&native),
        kind.backup_path(&wasm),
        kind.backup_path(&manifest),
        kind.backup_path(&receipt),
    ];

    let mut removed = false;
    for path in &candidates {
        if path.is_file() {
            fs::remove_file(path)
                .map_err(|err| format!("Failed to remove layer '{name}': {err}"))?;
            removed = true;
        }
    }
    if removed {
        Ok(())
    } else {
        Err(format!(
            "Layer '{name}' is not installed (not found in {})",
            directory.display()
        ))
    }
}

pub fn find_layer_binary(name: &str) -> Option<PathBuf> {
    // Only explicit paths (with a separator) may bypass the installed-name
    // lookup. A bare file in the current directory must never shadow an
    // installed layer.
    if (name.contains('/') || name.contains('\\')) && Path::new(name).is_file() {
        return Some(PathBuf::from(name));
    }
    crate::install_support::validate_guest_name(name).ok()?;

    let directory = default_layer_dir();
    for candidate in [
        directory.join(layer_binary_name(name)),
        directory.join(layer_wasm_name(name)),
    ] {
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    if let Ok(dev_dir) = env::var("XFETCH_LAYER_DEV_DIR") {
        let dev = PathBuf::from(dev_dir);
        for candidate in [
            dev.join(layer_binary_name(name)),
            dev.join(layer_wasm_name(name)),
        ] {
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    if let Ok(path) = env::var("PATH") {
        for directory in env::split_paths(&path) {
            for binary in [layer_binary_name(name), layer_wasm_name(name)] {
                let candidate = directory.join(binary);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }

    None
}

/// Runs the layer `describe` operation and parses its metadata.
pub fn describe_layer(name: &str) -> Result<LayerDescription, String> {
    runner::describe_layer(name)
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
