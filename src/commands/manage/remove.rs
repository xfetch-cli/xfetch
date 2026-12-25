use std::fs;

use crate::addons::model::AddonKind;
use crate::commands::{
    command_binary_name, command_manifest_name, command_wasm_name, default_command_dir,
};

pub fn remove_command(name: &str) -> Result<(), String> {
    let kind = AddonKind::Command;
    let directory = default_command_dir();
    let native = directory.join(command_binary_name(name));
    let wasm = directory.join(command_wasm_name(name));
    let manifest = directory.join(command_manifest_name(name));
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
                .map_err(|err| format!("Failed to remove command '{name}': {err}"))?;
            removed = true;
        }
    }
    if removed {
        Ok(())
    } else {
        Err(format!(
            "Command '{name}' is not installed (not found in {})",
            directory.display()
        ))
    }
}
