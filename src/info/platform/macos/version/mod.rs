//! macOS version mapping for the logo catalog (`--gen-config`), mirror of
//! `windows/version.rs`.
//!
//! sinf's `os_version()` returns version strings like `"24.0"` (macOS 15 /
//! Sequoia); the numeric major version decides the catalog id.

mod mapping;

#[allow(unused_imports)]
pub use mapping::{detect_os_ids, macos_version_id};

#[cfg(test)]
mod tests;
