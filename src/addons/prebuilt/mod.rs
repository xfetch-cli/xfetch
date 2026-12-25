//! Prebuilt addon resolution and installation.
//!
//! Remote name installs and `install --all` prefer published artifacts so a
//! fresh machine does not need `git` or a Rust toolchain:
//!
//! - guest runtimes advertise their artifact through the installed runtime
//!   layer selected by the catalog entry's `runtime`;
//! - native addons advertise one URL + digest per target in
//!   `xfetch-artifacts.json`.
//!
//! Both are read from the repository's raw URL derived from the catalog
//! entry. When neither exists (custom repositories, unsupported platform) the
//! caller can fall back to a source build.

mod all;
mod artifact;
mod executable;
mod index;
mod install;
mod manifest;
mod native;
mod repo;
mod resolve;
mod targets;

#[cfg(test)]
mod tests;

pub use all::install_all;
pub use artifact::PrebuiltArtifact;
pub use install::install;
pub(crate) use install::install_artifact;
pub use resolve::resolve;
#[allow(unused_imports)]
pub use targets::host_target_keys;
