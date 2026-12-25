//! Detects how the running binary was installed.
//!
//! The updater never guesses when it can avoid it: install receipts written by
//! the PowerShell installers win over path heuristics, and `cargo install
//! --list` distinguishes a crates.io install from a source checkout. An
//! unrecognized path is never replaced automatically.

mod cargo;
mod detect;
mod detected;
mod source;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

pub use detect::detect;
pub use detected::DetectedInstall;
pub use source::InstallSource;

#[allow(unused_imports)]
pub(crate) use cargo::{CargoInstallKind, parse_cargo_install_list};
pub(crate) use detected::InstallPaths;

#[cfg(test)]
mod tests;
