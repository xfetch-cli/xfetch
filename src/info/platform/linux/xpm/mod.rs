//! Package counts for the X package manager (`xpm`) and its AUR helper
//! (`xpm-aur`).
//!
//! `xpm` keeps its own local database at `/var/lib/xpm/local` and mirrors
//! transactions into pacman's local database at `/var/lib/pacman/local`. The
//! `xpm` count is the union of both databases, which is the locally installed
//! set xpm can see; pacman-only packages are included because xpm shares that
//! database through the mirror.
//!
//! Each xpm `<package>/version` file marks a valid installed package and
//! `<package>/origin` records the repository it came from. The native X
//! repository is `x`, so packages with that origin are reported as `xp`
//! (native `.xp` packages). Packages pulled from Arch repositories through
//! xpm's pacman compatibility layer still count towards the `xpm` total but
//! not towards `xp`.
//!
//! `xpm-aur` tracks the AUR packages it installed in
//! `$XDG_STATE_HOME/xpm-aur/state.json`; the count is the number of installed
//! split outputs across all tracked package bases. The sidecar is intersected
//! with the shared installed set so only packages that are actually installed
//! are counted.

mod parse;
mod probe;
mod state;

use std::path::Path;

use probe::{
    PACMAN_DB_DIR, X_NATIVE_REPOS, XPM_BINARY, XPM_DB_DIR, command_exists, count_xp_packages,
    installed_package_names, pacman_package_names,
};

pub const XPM_LABEL: &str = "xpm";
pub const XP_LABEL: &str = "xp";
pub const XPM_AUR_LABEL: &str = "xpm-aur";

pub(crate) use probe::pacman_db_package_count;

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

#[cfg(test)]
use parse::{ORIGIN_FILE, PACMAN_DESC_FILE, VERSION_FILE};
#[cfg(test)]
use state::count_xpm_aur_packages;
#[cfg(test)]
use std::collections::HashSet;
#[cfg(test)]
use std::path::PathBuf;

#[cfg(test)]
mod tests;
