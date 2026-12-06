//! Android package counting.
//!
//! Termux keeps its dpkg database under `$PREFIX`
//! (`/data/data/com.termux/files/usr`) instead of `/var`, so the Linux fast
//! path misses it. The shared Linux implementation accepts that extra path.

use std::path::PathBuf;

/// Termux dpkg database, relative to `$PREFIX`.
const TERMUX_DPKG_DB_SUFFIX: &str = "var/lib/dpkg/status";

/// Termux exports `PREFIX`; other environments that also export it are
/// ignored by checking for the app package directory.
fn termux_dpkg_db() -> Option<PathBuf> {
    let prefix = std::env::var_os("PREFIX")?;
    let prefix = PathBuf::from(prefix);
    prefix
        .to_string_lossy()
        .contains("com.termux")
        .then(|| prefix.join(TERMUX_DPKG_DB_SUFFIX))
}

pub fn get_packages_breakdown() -> Vec<(String, String)> {
    let dpkg_db = termux_dpkg_db();
    crate::info::platform::linux::packages::get_packages_breakdown_with(dpkg_db.as_deref())
}
