pub mod install;
pub mod manage;
mod runner;
mod types;

mod constants;
mod discovery;
mod naming;

pub use constants::DEFAULT_EXTENSION_REPO;
pub use discovery::find_extension_binary;
pub use install::install_extension;
pub use manage::{list_extensions, remove_extension};
pub use naming::{
    default_extension_dir, extension_binary_name, extension_manifest_name, extension_wasm_name,
};
pub use runner::{describe_config_provider, run_config_provider};

pub(crate) use constants::{EXE_EXT, EXTENSION_PREFIX};
pub(crate) use naming::extract_extension_name;

#[cfg(test)]
mod tests;
