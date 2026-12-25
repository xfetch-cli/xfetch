use std::env;
use std::path::{Path, PathBuf};

use crate::layers::{default_layer_dir, layer_binary_name, layer_wasm_name};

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
