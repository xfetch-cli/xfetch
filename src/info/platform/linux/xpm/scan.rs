//! Database scanning for xpm and pacman packages.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::parallel;
use super::parse::{ORIGIN_FILE, VERSION_FILE, is_dot_entry, pacman_desc_name};
use super::probe::PACMAN_DB_DIR;

fn package_dirs(db: &Path) -> Option<Vec<(String, PathBuf)>> {
    let entries = std::fs::read_dir(db).ok()?;
    let mut dirs = Vec::new();
    for entry in entries.flatten() {
        if !entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false) {
            continue;
        }
        if is_dot_entry(&entry.file_name()) {
            continue;
        }
        dirs.push((
            entry.file_name().to_string_lossy().into_owned(),
            entry.path(),
        ));
    }
    Some(dirs)
}

/// Returns the names of packages installed in the xpm local database.
///
/// A directory counts only when it contains a `version` file, matching what
/// `xpm query` reports, and dot-prefixed entries are ignored.
pub(super) fn installed_package_names(db: &Path) -> Option<HashSet<String>> {
    let dirs = package_dirs(db)?;
    let names = parallel::map(&dirs, |(name, path)| {
        path.join(VERSION_FILE).is_file().then(|| name.clone())
    });
    Some(names.into_iter().flatten().collect())
}

/// Returns the names of packages in pacman's local database.
///
/// pacman names its entries `<package>-<version>-<release>` and stores the
/// exact name in `desc`; xpm-mirrored entries also land here in that format.
/// xpm-style entries (`<package>/version`) are accepted too, in case xpm is
/// configured to use this directory directly.
pub(super) fn pacman_package_names(db: &Path) -> Option<HashSet<String>> {
    let dirs = package_dirs(db)?;
    let names = parallel::map(&dirs, |(name, path)| {
        if path.join(VERSION_FILE).is_file() {
            Some(name.clone())
        } else {
            pacman_desc_name(path)
        }
    });
    Some(names.into_iter().flatten().collect())
}

/// Counts the packages in pacman's local database.
///
/// Used as a fallback when neither xpm nor the `pacman` command is available
/// but the shared database still exists.
pub(crate) fn pacman_db_package_count() -> Option<usize> {
    pacman_package_names(Path::new(PACMAN_DB_DIR)).map(|names| names.len())
}

/// Counts installed packages whose recorded origin is a native X repository.
pub(super) fn count_xp_packages(
    db: &Path,
    installed: &HashSet<String>,
    native_repos: &[&str],
) -> usize {
    let names: Vec<&str> = installed.iter().map(String::as_str).collect();
    parallel::map(&names, |name| {
        std::fs::read_to_string(db.join(*name).join(ORIGIN_FILE))
            .ok()
            .is_some_and(|origin| native_repos.contains(&origin.trim()))
    })
    .into_iter()
    .filter(|matches| *matches)
    .count()
}
