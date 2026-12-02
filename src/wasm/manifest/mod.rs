#![cfg_attr(not(feature = "wasm"), allow(dead_code))]
//! WebAssembly artifact manifests.
//!
//! A manifest declares the artifact identity, the guest shape, the capability
//! allowlists and the runtime limits. It is resolved in this order:
//!
//! 1. Sidecar JSON next to the artifact: `<stem>.json`
//!    (e.g. `xfetch-plugin-weather.wasm` -> `xfetch-plugin-weather.json`).
//! 2. Custom section embedded in the binary under `xfetch:manifest`.
//! 3. An empty default: no capabilities, conservative limits. Pure
//!    stdin/stdout guests keep working with no manifest at all.
//!
//! Capabilities are deny-by-default. A malformed sidecar is a hard error so
//! authors notice mistakes instead of silently running without permissions.

mod model;
mod source;
mod util;

#[allow(unused_imports)]
pub use model::{
    Capabilities, ExecCapability, FsEntry, FsMode, HttpCapability, Limits, LoadedManifest,
    MANIFEST_SECTION, MANIFEST_VERSION, Manifest, ManifestSource,
};
#[allow(unused_imports)]
pub use source::{display_name, load, read_custom_section, sidecar_path};

#[cfg(test)]
use std::path::{Path, PathBuf};
#[cfg(test)]
#[allow(unused_imports)]
pub(crate) use util::{normalize, read_var_u32};

#[cfg(test)]
mod tests;
