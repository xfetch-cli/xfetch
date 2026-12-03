//! Self-update support (`xfetch update`).
//!
//! The command never guesses: it detects how this binary was installed and
//! only touches the file when doing so is safe.
//!
//! - `--check` reports whether a newer release exists without installing.
//! - Installs done with the prebuilt installer are updated in place on Unix
//!   and Windows. The release asset is downloaded, verified against the
//!   published `SHA256SUMS`, extracted to a temporary file and moved over the
//!   current executable. A single backup (`xfetch.bak` / `xfetch.exe.bak`)
//!   keeps the previous binary for rollback and is overwritten on every update.
//! - `cargo install` binaries are updated through `cargo install --force`.
//!   Binaries built from a checkout (`cargo install --path`, `install.ps1`)
//!   are rebuilt from their source when the checkout still exists.
//! - winget installs are delegated to `winget upgrade`; xfetch never replaces
//!   a winget-managed file itself.
//! - Package-manager installs and unrecognized local builds are never
//!   replaced; the command prints the right command instead.

mod cargo;
mod flow;
mod github;
mod install;
mod platform;
mod prebuilt;
mod provenance;
mod receipt;
mod signature;
mod version;

pub use flow::{UpdateOptions, UpdateOutcome, rollback, run};

/// Package identifier used by the winget manifest.
#[cfg(windows)]
pub const WINGET_PACKAGE_ID: &str = "Xfetch-cli.Xfetch";

#[cfg(all(test, unix))]
pub(crate) use flow::api_base;
#[cfg(test)]
pub(crate) use flow::recommended_command;
#[cfg(test)]
pub(crate) use version::parse_version_output;

#[cfg(test)]
use crate::update::github::Release;
#[cfg(test)]
use crate::update::provenance::{DetectedInstall, InstallSource};
#[cfg(test)]
use semver::Version;
#[cfg(test)]
use std::path::PathBuf;

#[cfg(test)]
mod tests;
