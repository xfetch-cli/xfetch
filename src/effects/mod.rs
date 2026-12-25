//! Effects: installable intro animations for the content lines.
//!
//! The core renders the info lines, hands them to an effect binary
//! (`xfetch-effect-<name>`, protocol from `xfetch-effect-api`), and plays the
//! returned frames before settling on the final content. Effects are opt-in:
//! a missing binary just skips the effect (no behavior change).
//!
//! Binaries are resolved like plugins: `~/.config/xfetch/effects/` and PATH.
//! `xfetch effects install` builds and installs them from the
//! `xfetch-cli/effects` repository.

pub mod install;
pub mod manage;

mod constants;
mod discovery;
mod naming;
mod paths;
mod run;

#[cfg(test)]
use crate::config::EffectConfig;
#[cfg(test)]
use std::path::Path;

pub use constants::DEFAULT_EFFECT_REPO;
pub use discovery::find_effect_binary;
pub use install::install_effect;
pub use manage::{list_effects, remove_effect};
pub use naming::{
    default_effect_dir, default_effect_repo, effect_binary_name, effect_manifest_name,
    effect_wasm_name,
};
pub use run::run_effect;

pub(crate) use constants::{
    CARGO_CMD, CARGO_TOML, CONFIG_DIR_NAME, EFFECT_PREFIX, ENV_CARGO_NET_GIT_FETCH_WITH_CLI,
    ENV_EFFECT_REPO, EXE_EXT, TARGET_RELEASE,
};
pub(crate) use naming::extract_effect_name;

#[cfg(test)]
mod tests;
