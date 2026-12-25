use super::naming::{extension_binary_name, extension_wasm_name};
use crate::config::config_search_dirs;
use std::env;
use std::path::{Path, PathBuf};

pub fn find_extension_binary(name: &str) -> Option<PathBuf> {
    let names = [extension_binary_name(name), extension_wasm_name(name)];

    for config_dir in config_search_dirs() {
        let xfetch_dir = config_dir.join("xfetch");

        for binary_name in &names {
            let in_extensions = xfetch_dir.join("extensions").join(binary_name);
            if in_extensions.is_file() {
                return Some(in_extensions);
            }

            let in_plugins = xfetch_dir.join("plugins").join(binary_name);
            if in_plugins.is_file() {
                return Some(in_plugins);
            }
        }
    }

    if let Ok(path) = env::var("PATH") {
        for dir in env::split_paths(&path) {
            for binary_name in &names {
                let candidate = dir.join(binary_name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }

    // Development-time wasm targets in sibling source directories.
    if let Ok(cwd) = env::current_dir()
        && let Some(candidate) = candidate_extension_wasm_from(&cwd, name)
    {
        return Some(candidate);
    }

    None
}

/// Looks for a built extension wasm artifact in conventional development
/// locations (`target/wasm32-wasip1/release/xfetch-extension-<name>.wasm`)
/// while walking up from the working directory.
fn candidate_extension_wasm_from(base: &Path, name: &str) -> Option<PathBuf> {
    let binary_name = extension_wasm_name(name);
    let mut current = Some(base);
    while let Some(dir) = current {
        for sub in ["extensions", "extensions/extensions"] {
            for target in ["wasm32-wasip1", "wasm32-wasi"] {
                let candidate = dir
                    .join(sub)
                    .join(format!("target/{}/release", target))
                    .join(&binary_name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
        current = dir.parent();
    }
    None
}
