use std::path::Path;

use super::probe::{PACMAN_DB_DIR, X_NATIVE_REPOS, XPM_BINARY, XPM_DB_DIR, command_exists};
use super::scan::{count_xp_packages, installed_package_names, pacman_package_names};
use super::state;

pub const XPM_LABEL: &str = "xpm";
pub const XP_LABEL: &str = "xp";
pub const XPM_AUR_LABEL: &str = "xpm-aur";

/// Returns the `xpm`, `xp` and `xpm-aur` counts that apply to this machine.
///
/// The list is empty when xpm is not present. `xp` is always present alongside
/// `xpm` (it may be zero) so the native package count is explicit. `xpm-aur`
/// is only present when its state file can be read. Every count is derived
/// from locally installed packages; remote catalogs are never queried.
pub fn package_counts() -> Vec<(&'static str, usize)> {
    let xpm_db = Path::new(XPM_DB_DIR);
    let xpm_names = installed_package_names(xpm_db).unwrap_or_default();
    let pacman_names = pacman_package_names(Path::new(PACMAN_DB_DIR)).unwrap_or_default();

    if xpm_names.is_empty() && !xpm_db.is_dir() && !command_exists(XPM_BINARY) {
        return Vec::new();
    }

    let mut installed = xpm_names.clone();
    installed.extend(pacman_names);

    let mut counts = vec![(XPM_LABEL, installed.len())];

    let native = count_xp_packages(xpm_db, &xpm_names, X_NATIVE_REPOS);
    counts.push((XP_LABEL, native));

    let state = state::xpm_aur_state_path();
    if let Some(count) = state
        .as_deref()
        .and_then(|path| state::count_xpm_aur_packages(path, &installed))
    {
        counts.push((XPM_AUR_LABEL, count));
    }

    counts
}
