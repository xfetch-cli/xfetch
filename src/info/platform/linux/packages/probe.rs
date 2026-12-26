use crate::info::platform::linux::xpm;
use crate::info::platform::shared::packages::{
    PackageCheck, format_package_count, run_package_checks,
};

use super::checks::{CHECKS, PACMAN_CMD, SNAP_CMD};
use super::db::{db_package_counts, snapd_running};

pub fn get_packages_breakdown() -> Vec<(String, String)> {
    let db_counts = db_package_counts();
    let pacman_db = xpm::pacman_db_has_packages();
    let pending: Vec<PackageCheck> = CHECKS
        .iter()
        .filter(|check| {
            (check.binary != SNAP_CMD || snapd_running())
                && (check.binary != PACMAN_CMD || pacman_db)
                && !db_counts.iter().any(|(c, _)| *c == check.label)
        })
        .cloned()
        .collect();
    let cmd_counts = run_package_checks(&pending);
    let mut breakdown: Vec<(String, String)> = CHECKS
        .iter()
        .filter_map(|check| {
            if let Some((_, n)) = db_counts.iter().find(|(c, _)| *c == check.label) {
                Some((
                    check.label.to_string(),
                    format_package_count(*n, check.label),
                ))
            } else if check.binary == SNAP_CMD && !snapd_running() {
                None
            } else {
                cmd_counts.iter().find(|(c, _)| c == check.label).cloned()
            }
        })
        .collect();

    for (label, count) in xpm::package_counts() {
        breakdown.push((label.to_string(), format_package_count(count, label)));
    }

    let covered = breakdown
        .iter()
        .any(|(label, _)| label == xpm::XPM_LABEL || label == PACMAN_CMD);
    if !covered && let Some(count) = xpm::pacman_db_package_count() {
        breakdown.insert(
            0,
            (
                PACMAN_CMD.to_string(),
                format_package_count(count, PACMAN_CMD),
            ),
        );
    }

    breakdown
}
