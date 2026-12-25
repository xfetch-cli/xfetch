//! Windows version mapping for the logo catalog (`--gen-config`).
//!
//! sinf's `os_version()` returns NT kernel strings like `"10.0.19045"`;
//! Windows 11 also reports `10.0` (build >= 22000), so the build number
//! decides. Substring matching on digits is unreliable (`"10.0.17763"`
//! contains a `7`), so this maps by version prefix + build.

mod mapping;

pub use mapping::windows_version_id;

#[cfg(test)]
mod tests;
