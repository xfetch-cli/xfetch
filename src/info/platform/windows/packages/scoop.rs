use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::info::platform::shared::packages::{
    PACKAGE_CHECK_TIMEOUT, count_scoop_output, format_package_count, run_package_check_stdout,
};

pub(super) const SCOOP_CMD: &str = "scoop";
/// Scoop is a PowerShell script whose PATH shim is `scoop.cmd`; Windows
/// `CreateProcess` only appends `.exe`, so a bare `scoop` never resolves.
const SCOOP_SHIM: &str = "scoop.cmd";

/// `scoop list` through the shim, falling back to the bare name for
/// installs that expose a real `scoop.exe`.
fn run_scoop_list() -> Option<String> {
    for cmd in [SCOOP_SHIM, SCOOP_CMD] {
        if let Some(stdout) = run_package_check_stdout(cmd, &["list"], PACKAGE_CHECK_TIMEOUT) {
            return Some(stdout);
        }
    }
    None
}

/// Counts install directories directly, mirroring `installed_apps` in Scoop:
/// user apps live under `$SCOOP\apps` (default `%USERPROFILE%\scoop\apps`)
/// and global apps under `$SCOOP_GLOBAL\apps` (default
/// `%ProgramData%\scoop\apps`), skipping the `scoop` core app itself.
pub(super) fn count_app_dirs(root: &Path) -> usize {
    let Ok(entries) = fs::read_dir(root.join("apps")) else {
        return 0;
    };
    entries
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().is_dir())
        .filter(|entry| {
            !entry
                .file_name()
                .to_string_lossy()
                .eq_ignore_ascii_case("scoop")
        })
        .count()
}

fn non_empty_env(name: &str) -> Option<PathBuf> {
    env::var_os(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn scoop_roots() -> Vec<PathBuf> {
    let user = non_empty_env("SCOOP").or_else(|| {
        non_empty_env("USERPROFILE")
            .or_else(dirs::home_dir)
            .map(|home| home.join("scoop"))
    });
    let global = non_empty_env("SCOOP_GLOBAL")
        .or_else(|| non_empty_env("ProgramData").map(|dir| dir.join("scoop")));
    user.into_iter().chain(global).collect()
}

/// Fast path: counts Scoop install directories in-process instead of paying
/// for a `cmd.exe` + PowerShell startup per fetch. Returns `None` when no
/// apps directory exists so the probe can fall back to `scoop list` (for
/// custom layouts or installs that only respond through the shim).
fn scoop_fast_count() -> Option<usize> {
    let roots = scoop_roots();
    if !roots.iter().any(|root| root.join("apps").is_dir()) {
        return None;
    }
    Some(roots.iter().map(|root| count_app_dirs(root)).sum())
}

/// Package entry for Scoop, or `None` when it is not installed or has no
/// apps (`scoop list` exits non-zero with an empty install, so it was never
/// reported in that case).
pub(super) fn scoop_breakdown() -> Option<(String, String)> {
    let count = match scoop_fast_count() {
        Some(0) => return None,
        Some(count) => count,
        None => count_scoop_output(&run_scoop_list()?),
    };
    Some((
        SCOOP_CMD.to_string(),
        format_package_count(count, SCOOP_CMD),
    ))
}
