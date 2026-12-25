use std::env;
use std::path::{Path, PathBuf};

use crate::commands::{command_binary_name, command_wasm_name, default_command_dir};

pub fn find_command_binary(name: &str) -> Option<PathBuf> {
    let direct = Path::new(name);
    if direct.is_file() {
        return Some(direct.to_path_buf());
    }

    let directory = default_command_dir();
    for candidate in [
        directory.join(command_binary_name(name)),
        directory.join(command_wasm_name(name)),
    ] {
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    if let Ok(dev_dir) = env::var("XFETCH_COMMAND_DEV_DIR") {
        let dev = PathBuf::from(dev_dir);
        for candidate in [
            dev.join(command_binary_name(name)),
            dev.join(command_wasm_name(name)),
        ] {
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    if let Ok(path) = env::var("PATH") {
        for directory in env::split_paths(&path) {
            for binary in [command_binary_name(name), command_wasm_name(name)] {
                let candidate = directory.join(binary);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }

    None
}
