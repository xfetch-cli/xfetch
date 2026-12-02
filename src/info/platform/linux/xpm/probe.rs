//! Local database probing for xpm and pacman packages.

use std::collections::HashSet;
use std::path::Path;

use super::parse::{VERSION_FILE, is_dot_entry, pacman_desc_name};

pub(super) const XPM_DB_DIR: &str = "/var/lib/xpm/local";
pub(super) const PACMAN_DB_DIR: &str = "/var/lib/pacman/local";
pub(super) const XPM_BINARY: &str = "xpm";

/// Repository names that publish native X packages. `x` is the native endpoint
/// used by `xpm`'s example configuration; extend this list if more native
/// repositories are added.
pub(super) const X_NATIVE_REPOS: &[&str] = &["x"];

/// Returns the names of packages installed in the xpm local database.
///
/// A directory counts only when it contains a `version` file, matching what
/// `xpm query` reports, and dot-prefixed entries are ignored.
pub(super) fn installed_package_names(db: &Path) -> Option<HashSet<String>> {
    let mut names = HashSet::new();

    for entry in std::fs::read_dir(db).ok()?.filter_map(Result::ok) {
        if !entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false) {
            continue;
        }
        if is_dot_entry(&entry.file_name()) {
            continue;
        }
        if !entry.path().join(VERSION_FILE).is_file() {
            continue;
        }
        names.insert(entry.file_name().to_string_lossy().into_owned());
    }

    Some(names)
}

/// Returns the names of packages in pacman's local database.
///
/// pacman names its entries `<package>-<version>-<release>` and stores the
/// exact name in `desc`; xpm-mirrored entries also land here in that format.
/// xpm-style entries (`<package>/version`) are accepted too, in case xpm is
/// configured to use this directory directly.
pub(super) fn pacman_package_names(db: &Path) -> Option<HashSet<String>> {
    let mut names = HashSet::new();

    for entry in std::fs::read_dir(db).ok()?.filter_map(Result::ok) {
        if !entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false) {
            continue;
        }
        if is_dot_entry(&entry.file_name()) {
            continue;
        }

        if entry.path().join(VERSION_FILE).is_file() {
            names.insert(entry.file_name().to_string_lossy().into_owned());
            continue;
        }

        if let Some(name) = pacman_desc_name(&entry.path()) {
            names.insert(name);
        }
    }

    Some(names)
}

/// Counts the packages in pacman's local database.
///
/// Used as a fallback when neither xpm nor the `pacman` command is available
/// but the shared database still exists.
pub(crate) fn pacman_db_package_count() -> Option<usize> {
    pacman_package_names(Path::new(PACMAN_DB_DIR)).map(|names| names.len())
}

pub(super) fn command_exists(name: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|paths| std::env::split_paths(&paths).any(|dir| dir.join(name).is_file()))
}

/// Counts installed packages whose recorded origin is a native X repository.
pub(super) fn count_xp_packages(
    db: &Path,
    installed: &HashSet<String>,
    native_repos: &[&str],
) -> usize {
    installed
        .iter()
        .filter(|name| {
            std::fs::read_to_string(db.join(name).join(super::parse::ORIGIN_FILE))
                .ok()
                .is_some_and(|origin| native_repos.contains(&origin.trim()))
        })
        .count()
}
