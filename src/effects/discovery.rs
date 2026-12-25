use super::paths::candidate_effect_wasm_from;
use crate::config::config_search_dirs;
use crate::effects::{effect_binary_name, effect_wasm_name};
use std::env;
use std::path::PathBuf;

fn find_in_path(binary_name: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(binary_name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// Locates an installed effect binary (`xfetch-effect-<name>`) in the config
/// dir (`xfetch/effects/`, falling back to `xfetch/plugins/`) and PATH.
pub fn find_effect_binary(name: &str) -> Option<PathBuf> {
    let names = [effect_binary_name(name), effect_wasm_name(name)];

    for binary_name in &names {
        if let Some(path) = find_in_path(binary_name) {
            return Some(path);
        }
    }

    for config_dir in config_search_dirs() {
        for binary_name in &names {
            let candidates = [
                config_dir.join("xfetch").join("effects").join(binary_name),
                config_dir.join("xfetch").join("plugins").join(binary_name),
            ];
            for candidate in candidates {
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }

    // Development-time wasm targets in sibling source directories.
    if let Ok(cwd) = env::current_dir()
        && let Some(candidate) = candidate_effect_wasm_from(&cwd, name)
    {
        return Some(candidate);
    }

    None
}
