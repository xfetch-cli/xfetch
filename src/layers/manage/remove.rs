use std::fs;

use crate::addons::model::AddonKind;
use crate::layers::{default_layer_dir, layer_binary_name, layer_manifest_name, layer_wasm_name};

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
