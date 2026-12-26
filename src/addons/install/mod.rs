//! Helpers for direct guest installs and post-install addon identity.

mod direct;
mod infer;
mod manifest;
mod platform;

pub use direct::install_direct;
pub use infer::infer_name;
#[allow(unused_imports)]
pub use manifest::parse_manifest;

#[cfg(test)]
mod tests;
