//! Version discovery helpers for the updater.

use semver::Version;
use std::path::Path;
use std::process::Command;

/// Reads the version printed by `xfetch --version`.
pub(super) fn installed_version(executable: &Path) -> Option<Version> {
    let output = Command::new(executable).arg("--version").output().ok()?;
    if !output.status.success() {
        return None;
    }
    parse_version_output(&String::from_utf8_lossy(&output.stdout))
        .or_else(|| parse_version_output(&String::from_utf8_lossy(&output.stderr)))
}

pub(crate) fn parse_version_output(output: &str) -> Option<Version> {
    let token = output.split_whitespace().nth(1)?;
    Version::parse(token.trim_start_matches('v')).ok()
}
