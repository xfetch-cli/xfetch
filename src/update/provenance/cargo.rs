use super::detected::DetectedInstall;
use super::source::InstallSource;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The two shapes reported by `cargo install --list` for `xfetch-cli`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CargoInstallKind {
    /// Installed from crates.io.
    Registry,
    /// Installed from a checkout (`cargo install --path`, `install.ps1`).
    Source(PathBuf),
}

pub(super) fn refine_cargo_install() -> DetectedInstall {
    match cargo_install_kind() {
        Some(CargoInstallKind::Source(path)) => DetectedInstall {
            source: InstallSource::SourceBuild,
            source_path: Some(path),
        },
        Some(CargoInstallKind::Registry) | None => DetectedInstall::new(InstallSource::Cargo),
    }
}

fn cargo_install_kind() -> Option<CargoInstallKind> {
    let output = crate::subprocess::run_cmd_with_stdin_timeout(
        Path::new("cargo"),
        &["install", "--list"],
        None,
        Some(Duration::from_secs(15)),
    )?;
    if !output.status.success() {
        return None;
    }
    parse_cargo_install_list(&String::from_utf8_lossy(&output.stdout))
}

/// Parses the `cargo install --list` output for the `xfetch-cli` entry.
pub(crate) fn parse_cargo_install_list(output: &str) -> Option<CargoInstallKind> {
    for line in output.lines() {
        let line = line.trim();
        if !line.starts_with("xfetch-cli v") {
            continue;
        }
        if let (Some(start), Some(end)) = (line.find('('), line.rfind(')'))
            && end > start
        {
            return Some(CargoInstallKind::Source(PathBuf::from(
                &line[start + 1..end],
            )));
        }
        return Some(CargoInstallKind::Registry);
    }
    None
}
