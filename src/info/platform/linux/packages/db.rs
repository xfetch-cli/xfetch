use std::path::Path;

use super::checks::{APK_CMD, DPKG_CMD, FLATPAK_CMD, PORTAGE_LABEL, XBPS_CMD};
use super::fs_counts::{
    APK_DB, DPKG_DB, count_flatpak_apps, count_lines_with_prefix, count_portage_packages,
    count_void_packages,
};

/// When snapd is not running, `snap list` blocks forever on the snapd socket.
/// The socket only exists while the daemon is up, so probing it avoids spawning
/// `snap` (and its 3 s timeout) on systems without snapd — the count would be
/// zero anyway.
pub(super) fn snapd_running() -> bool {
    Path::new("/run/snapd.socket").exists() || Path::new("/run/snapd-snap.socket").exists()
}

/// Package counts read from the distro's own databases instead of subprocesses.
pub(super) fn db_package_counts() -> Vec<(&'static str, usize)> {
    let mut counts = Vec::new();
    if let Some(n) = count_lines_with_prefix(DPKG_DB, "Package:") {
        counts.push((DPKG_CMD, n));
    }
    if let Some(n) = count_lines_with_prefix(APK_DB, "P:") {
        counts.push((APK_CMD, n));
    }
    if let Some(n) = count_flatpak_apps() {
        counts.push((FLATPAK_CMD, n));
    }
    if let Some(n) = count_void_packages() {
        counts.push((XBPS_CMD, n));
    }
    if let Some(n) = count_portage_packages() {
        counts.push((PORTAGE_LABEL, n));
    }
    counts
}
