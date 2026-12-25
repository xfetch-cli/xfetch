//! Install receipts written by the platform installers.
//!
//! A path alone cannot always tell how a binary was installed: the default
//! prebuilt directory on Windows can also receive a manually copied build, and
//! a `cargo install --path` binary lives next to a crates.io install. The
//! installers therefore leave a small JSON receipt that the updater reads
//! first. Receipts are advisory: a missing or malformed file falls back to the
//! path-based detection in `provenance`.

mod load;
mod path;
mod types;

#[allow(unused_imports)]
pub use load::receipt_path;
#[allow(unused_imports)]
pub use types::{InstallReceipt, Method, SCHEMA_VERSION};

#[cfg(test)]
mod tests;
