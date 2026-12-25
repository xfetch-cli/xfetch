pub mod install;
pub mod manage;
pub mod run;

mod constants;
mod discovery;
mod naming;
mod paths;

pub use constants::DEFAULT_PLUGIN_REPO;
pub use discovery::find_plugin_binary;
pub use install::install_plugin;
pub use manage::{list_plugins, remove_plugin};
pub use naming::{
    default_plugin_dir, default_plugin_repo, plugin_binary_name, plugin_manifest_name,
    plugin_wasm_name,
};
pub use run::{run_info_plugin, run_logo_animation_plugin};
pub use xfetch_plugin_api::AnimationFrame;

pub(crate) use constants::{
    CARGO_CMD, CARGO_TOML, CONFIG_DIR_NAME, ENV_CARGO_NET_GIT_FETCH_WITH_CLI, ENV_PATH,
    ENV_PLUGIN_DEV_DIR, ENV_PLUGIN_REPO, EXE_EXT, GROUPED_PLUGIN_DIR, LEGACY_PLUGINS_DIR,
    PLUGIN_PREFIX, SIBLING_PLUGIN_REPO_DIR, TARGET_RELEASE,
};
pub(crate) use naming::extract_plugin_name;
pub(crate) use paths::{
    candidate_plugin_binary_paths_from, candidate_plugin_dirs_from, candidate_wasm_paths_from,
};

#[cfg(test)]
use std::path::PathBuf;

#[cfg(test)]
mod tests;
