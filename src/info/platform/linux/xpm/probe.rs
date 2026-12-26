//! Local database probing for xpm and pacman packages.

pub(super) const XPM_DB_DIR: &str = "/var/lib/xpm/local";
pub(super) const PACMAN_DB_DIR: &str = "/var/lib/pacman/local";
pub(super) const XPM_BINARY: &str = "xpm";

/// Repository names that publish native X packages. `x` is the native endpoint
/// used by `xpm`'s example configuration; extend this list if more native
/// repositories are added.
pub(super) const X_NATIVE_REPOS: &[&str] = &["x"];

pub(super) fn command_exists(name: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|paths| std::env::split_paths(&paths).any(|dir| dir.join(name).is_file()))
}

/// Whether pacman's local database contains at least one installed package.
///
/// When the database is empty, `pacman -Qn`/`-Qm` cannot report anything, so
/// the package probe skips spawning them.
pub(crate) fn pacman_db_has_packages() -> bool {
    let Ok(entries) = std::fs::read_dir(PACMAN_DB_DIR) else {
        return true;
    };
    entries.flatten().any(|entry| {
        entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false)
            && !super::parse::is_dot_entry(&entry.file_name())
    })
}
