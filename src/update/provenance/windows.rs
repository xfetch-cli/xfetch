//! Windows path-based install provenance.
//!
//! The classifier is deliberately conservative. Windows has no single
//! package-ownership database for portable binaries, so unknown locations are
//! never treated as writable prebuilt installs. The PowerShell installers
//! write a receipt that resolves the default prebuilt directory without
//! guessing.

use super::{InstallPaths, InstallSource};
use std::path::{Path, PathBuf};

/// Classifies a Windows executable path.
pub(crate) fn classify(executable: &Path, paths: &InstallPaths) -> InstallSource {
    if is_winget_path(executable, paths) {
        return InstallSource::Winget;
    }

    if is_under(executable, paths.home.as_deref(), ".cargo/bin") {
        return InstallSource::Cargo;
    }

    // `install-prebuilt.ps1` uses this directory, but so can a manually copied
    // build. Without an install receipt this is intentionally unknown: the
    // user can force an in-place update with `--prebuilt`.
    if is_under(
        executable,
        paths.local_app_data.as_deref(),
        "Programs/xfetch/bin",
    ) || is_under(executable, paths.home.as_deref(), ".local/bin")
    {
        return InstallSource::Unknown;
    }

    InstallSource::Unknown
}

fn is_winget_path(executable: &Path, paths: &InstallPaths) -> bool {
    let candidates = [
        (paths.local_app_data.as_deref(), "Microsoft/WinGet/Links"),
        (paths.local_app_data.as_deref(), "Microsoft/WinGet/Packages"),
        (paths.program_files.as_deref(), "WinGet/Links"),
        (paths.program_files.as_deref(), "WinGet/Packages"),
        (paths.program_files_x86.as_deref(), "WinGet/Packages"),
    ];
    candidates
        .iter()
        .any(|(base, rest)| is_under(executable, *base, rest))
}

fn is_under(executable: &Path, base: Option<&Path>, rest: &str) -> bool {
    let Some(base) = base else {
        return false;
    };
    let mut prefix: PathBuf = base.to_path_buf();
    for component in rest.split('/') {
        prefix.push(component);
    }
    starts_with_ignore_case(executable, &prefix)
}

fn starts_with_ignore_case(path: &Path, prefix: &Path) -> bool {
    let path = normalized(path);
    let prefix = normalized(prefix);
    path == prefix || path.starts_with(&format!("{prefix}\\"))
}

fn normalized(path: &Path) -> String {
    let mut text = path.to_string_lossy().replace('/', "\\");
    if let Some(rest) = text.strip_prefix("\\\\?\\UNC\\") {
        text = format!("\\\\{}", rest);
    } else if let Some(rest) = text.strip_prefix("\\\\?\\") {
        text = rest.to_string();
    }
    text.make_ascii_lowercase();
    text.trim_end_matches('\\').to_string()
}

#[cfg(test)]
mod tests;
