use crate::config::config_search_dirs;
use crate::plugins::{
    CONFIG_DIR_NAME, ENV_PATH, LEGACY_PLUGINS_DIR, candidate_plugin_binary_paths_from,
    candidate_plugin_dirs_from, candidate_wasm_paths_from, plugin_binary_name, plugin_wasm_name,
};
use std::env;
use std::path::{Path, PathBuf};

fn find_in_path(binary_name: &str) -> Option<PathBuf> {
    let path_var = env::var_os(ENV_PATH)?;
    for dir in env::split_paths(&path_var) {
        let candidate = dir.join(binary_name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

pub fn find_plugin_binary(plugin_name: &str) -> Option<PathBuf> {
    let direct_path = Path::new(plugin_name);
    if direct_path.components().count() > 1 && direct_path.is_file() {
        return Some(direct_path.to_path_buf());
    }

    let names = [
        plugin_binary_name(plugin_name),
        plugin_wasm_name(plugin_name),
    ];

    for binary_name in &names {
        if let Some(path) = find_in_path(binary_name) {
            return Some(path);
        }
    }

    for config_dir in config_search_dirs() {
        for binary_name in &names {
            let in_config_dir = config_dir
                .join(CONFIG_DIR_NAME)
                .join(LEGACY_PLUGINS_DIR)
                .join(binary_name);
            if in_config_dir.is_file() {
                return Some(in_config_dir);
            }
        }
    }

    if let Ok(cwd) = env::current_dir() {
        for plugin_dir in candidate_plugin_dirs_from(&cwd, plugin_name) {
            for binary_name in &names {
                for candidate in candidate_plugin_binary_paths_from(&plugin_dir, binary_name) {
                    if candidate.is_file() {
                        return Some(candidate);
                    }
                }
                for candidate in candidate_wasm_paths_from(&plugin_dir, binary_name) {
                    if candidate.is_file() {
                        return Some(candidate);
                    }
                }
            }
        }
    }

    None
}
