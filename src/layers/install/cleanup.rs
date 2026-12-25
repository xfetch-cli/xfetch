use std::fs;

use crate::layers::{default_layer_dir, layer_binary_name, layer_manifest_name, layer_wasm_name};

pub(super) fn remove_native_runtime(name: &str) {
    let _ = fs::remove_file(default_layer_dir().join(layer_binary_name(name)));
}

pub(super) fn remove_wasm_artifact(name: &str) {
    let _ = fs::remove_file(default_layer_dir().join(layer_wasm_name(name)));
}

pub(super) fn remove_wasm_runtime(name: &str) {
    remove_wasm_artifact(name);
    let _ = fs::remove_file(default_layer_dir().join(layer_manifest_name(name)));
}
