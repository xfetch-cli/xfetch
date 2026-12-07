//! Layers: complete features installed as `xfetch-layer-<name>` addons.
//!
//! Unlike command addons, a layer is invoked directly as
//! `xfetch <name> [args...]` and can additionally hook the fetch pipeline
//! through the `layers` config list (`pre_fetch` and `post_render`).

pub mod hooks;
pub mod install;
pub mod manage;
pub mod runner;

#[cfg(test)]
mod tests;

use std::env;
use std::path::PathBuf;

use crate::config::config_dir;

pub use hooks::{run_post_render_hooks, run_pre_fetch_hooks};
pub use install::install_layer;
pub use manage::{describe_layer, find_layer_binary, list_layers, remove_layer};
pub use runner::run_layer_command;

const LAYER_PREFIX: &str = "xfetch-layer-";
const EXE_EXT: &str = ".exe";
const CONFIG_DIR_NAME: &str = "xfetch";
const LAYER_DIR_NAME: &str = "layers";
const ENV_LAYER_REPO: &str = "XFETCH_LAYER_REPO";

/// Default repository used when the routing catalog has no match. The `dev`
/// category is the first route and the fallback repository.
pub const DEFAULT_LAYER_REPO: &str = "https://github.com/xfetch-layers/dev.git";

pub fn default_layer_dir() -> PathBuf {
    config_dir().join(CONFIG_DIR_NAME).join(LAYER_DIR_NAME)
}

pub fn default_layer_repo() -> String {
    env::var(ENV_LAYER_REPO).unwrap_or_else(|_| DEFAULT_LAYER_REPO.to_string())
}

/// Native executable name for `name`.
pub fn layer_binary_name(name: &str) -> String {
    if cfg!(target_os = "windows") {
        format!("{LAYER_PREFIX}{name}{EXE_EXT}")
    } else {
        format!("{LAYER_PREFIX}{name}")
    }
}

/// Installed wasm artifact name: `xfetch-layer-<name>.wasm`.
///
/// Wasm names never include the native `.exe` suffix on Windows; the installer
/// writes `<prefix><name>.wasm` / `<prefix><name>.json` directly.
pub fn layer_wasm_name(name: &str) -> String {
    format!("{LAYER_PREFIX}{name}.wasm")
}

/// Sidecar manifest name next to the wasm artifact.
pub fn layer_manifest_name(name: &str) -> String {
    format!("{LAYER_PREFIX}{name}.json")
}
