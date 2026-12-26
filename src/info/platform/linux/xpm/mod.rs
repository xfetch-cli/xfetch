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

mod counts;
mod parallel;
mod parse;
mod probe;
mod scan;
mod state;

pub use counts::{XPM_LABEL, package_counts};
pub(crate) use probe::pacman_db_has_packages;
pub(crate) use scan::pacman_db_package_count;

#[cfg(test)]
use parse::{ORIGIN_FILE, PACMAN_DESC_FILE, VERSION_FILE};
#[cfg(test)]
use scan::{count_xp_packages, installed_package_names, pacman_package_names};
#[cfg(test)]
use state::count_xpm_aur_packages;

#[cfg(test)]
mod tests;
