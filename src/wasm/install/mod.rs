//! Installation helpers for wasm artifacts.
//!
//! Shared by the plugin, effect and extension installers. A wasm source
//! directory is recognized by any of:
//!
//! - a source manifest (`xfetch-<label>.json`, `<label>.json` or
//!   `<name>.json`) that declares a wasm runtime, `artifact`, `artifact_url`
//!   or `build`;
//! - a prebuilt artifact following the conventional locations
//!   (`artifact` field, `dist/<name>.wasm`, `<name>.wasm`,
//!   `xfetch-<label>-<name>.wasm`, or the cargo wasm targets).
//!
//! Installation copies the artifact as `<prefix><name>.wasm` and the manifest
//! as `<prefix><name>.json` (the sidecar convention the runtime resolves), so
//! installed wasm guests look exactly like native ones to the loaders.
//!
//! Remote sources can ship prebuilt artifacts through `artifact_url`, which
//! lets users install wasm guests without any language toolchain installed.

mod artifact;
mod build;
mod download;
mod plan;
mod util;

pub use artifact::{install, install_file};
pub use build::run_build;
pub use download::download_and_install;
#[allow(unused_imports)]
pub use plan::{InstallPlan, SourceAction, name_from_path, plan};

#[cfg(test)]
use std::path::PathBuf;

#[cfg(test)]
mod tests;
