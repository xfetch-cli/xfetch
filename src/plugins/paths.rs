use crate::plugins::{
    ENV_PLUGIN_DEV_DIR, GROUPED_PLUGIN_DIR, LEGACY_PLUGINS_DIR, SIBLING_PLUGIN_REPO_DIR,
    TARGET_RELEASE,
};
use std::env;
use std::path::{Path, PathBuf};

pub(crate) fn candidate_plugin_dirs_from(base_dir: &Path, plugin_name: &str) -> Vec<PathBuf> {
    let mut candidates = Vec::new();

    if let Ok(custom_dir) = env::var(ENV_PLUGIN_DEV_DIR) {
        let custom_dir = PathBuf::from(custom_dir);
        candidates.push(custom_dir.join(plugin_name));
        candidates.push(custom_dir.join(LEGACY_PLUGINS_DIR).join(plugin_name));
        candidates.push(
            custom_dir
                .join(SIBLING_PLUGIN_REPO_DIR)
                .join(GROUPED_PLUGIN_DIR)
                .join(plugin_name),
        );
    }

    candidates.push(base_dir.join(plugin_name));
    candidates.push(base_dir.join(LEGACY_PLUGINS_DIR).join(plugin_name));
    candidates.push(base_dir.join(SIBLING_PLUGIN_REPO_DIR).join(plugin_name));
    candidates.push(
        base_dir
            .join(SIBLING_PLUGIN_REPO_DIR)
            .join(GROUPED_PLUGIN_DIR)
            .join(plugin_name),
    );

    if let Some(parent) = base_dir.parent() {
        candidates.push(parent.join(SIBLING_PLUGIN_REPO_DIR).join(plugin_name));
        candidates.push(
            parent
                .join(SIBLING_PLUGIN_REPO_DIR)
                .join(GROUPED_PLUGIN_DIR)
                .join(plugin_name),
        );
    }

    candidates.dedup();
    candidates
}

pub(crate) fn candidate_plugin_binary_paths_from(
    plugin_dir: &Path,
    binary_name: &str,
) -> Vec<PathBuf> {
    let mut candidates = vec![
        plugin_dir.join(TARGET_RELEASE).join(binary_name),
        plugin_dir.join(binary_name),
    ];

    let mut current = plugin_dir.parent();
    while let Some(dir) = current {
        candidates.push(dir.join(TARGET_RELEASE).join(binary_name));
        current = dir.parent();
    }

    candidates.dedup();

    candidates
}

pub(crate) fn candidate_wasm_paths_from(plugin_dir: &Path, binary_name: &str) -> Vec<PathBuf> {
    let mut candidates = vec![
        plugin_dir
            .join("target/wasm32-wasip1/release")
            .join(binary_name),
        plugin_dir
            .join("target/wasm32-wasi/release")
            .join(binary_name),
    ];

    let mut current = plugin_dir.parent();
    while let Some(dir) = current {
        candidates.push(dir.join("target/wasm32-wasip1/release").join(binary_name));
        candidates.push(dir.join("target/wasm32-wasi/release").join(binary_name));
        current = dir.parent();
    }

    candidates.dedup();
    candidates
}
