use std::path::Path;

/// Databases that mirror what `dpkg --get-selections`, `apk info` and
/// `flatpak list --app` report, world-readable on every distro. Reading them
/// counts packages in microseconds instead of spawning a process (which on
/// WSL also pays for the execvp PATH search across the slow `/mnt/c` mounts).
///
/// Arch has no database entry: the pacman DB holds *all* installed packages,
/// official and AUR alike, so the split comes from `pacman -Qn` (official) /
/// `pacman -Qm` (foreign) below instead.
pub(super) const DPKG_DB: &str = "/var/lib/dpkg/status";
pub(super) const APK_DB: &str = "/var/lib/apk/db/installed";
const FLATPAK_SYSTEM_APP_DIR: &str = "/var/lib/flatpak/app";
const FLATPAK_USER_APP_DIR: &str = ".local/share/flatpak/app";
const VOID_DB_DIR: &str = "/var/db/xbps";
const PORTAGE_DB_DIR: &str = "/var/db/pkg";

pub(super) fn count_lines_with_prefix(path: &str, prefix: &str) -> Option<usize> {
    let content = std::fs::read_to_string(path).ok()?;
    Some(content.lines().filter(|l| l.starts_with(prefix)).count())
}

pub(super) fn count_dirs(path: &str) -> Option<usize> {
    Some(
        std::fs::read_dir(path)
            .ok()?
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
            .count(),
    )
}

/// Partial installs in Void's and Portage's databases are kept under
/// dot-prefixed entries (e.g. `.libfoo-1.0_1`) and must not be counted.
fn is_dot_entry(name: &std::ffi::OsStr) -> bool {
    name.to_str().is_some_and(|s| s.starts_with('.'))
}

/// Void: one directory per installed package under `/var/db/xbps/`
/// (matches `xbps-query -l`).
pub(super) fn count_void_packages() -> Option<usize> {
    Some(
        std::fs::read_dir(VOID_DB_DIR)
            .ok()?
            .filter_map(|e| e.ok())
            .filter(|e| {
                !is_dot_entry(&e.file_name()) && e.file_type().map(|t| t.is_dir()).unwrap_or(false)
            })
            .count(),
    )
}

/// Gentoo: `/var/db/pkg/<category>/<package>/` — count packages across all
/// category dirs (matches `qlist -I`).
pub(super) fn count_portage_packages() -> Option<usize> {
    let mut total = 0;
    for category in std::fs::read_dir(PORTAGE_DB_DIR).ok()?.flatten() {
        if is_dot_entry(&category.file_name())
            || !category.file_type().map(|t| t.is_dir()).unwrap_or(false)
        {
            continue;
        }
        if let Ok(entries) = std::fs::read_dir(category.path()) {
            total += entries
                .flatten()
                .filter(|e| {
                    !is_dot_entry(&e.file_name())
                        && e.file_type().map(|t| t.is_dir()).unwrap_or(false)
                })
                .count();
        }
    }
    Some(total)
}

pub(super) fn count_flatpak_apps() -> Option<usize> {
    let system = count_dirs(FLATPAK_SYSTEM_APP_DIR);
    let user = std::env::var_os("HOME").and_then(|home| {
        Path::new(&home)
            .join(FLATPAK_USER_APP_DIR)
            .to_str()
            .and_then(count_dirs)
    });
    match (system, user) {
        (Some(s), Some(u)) => Some(s + u),
        (Some(s), None) => Some(s),
        (None, Some(u)) => Some(u),
        (None, None) => None,
    }
}
