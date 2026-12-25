mod checks;
mod db;
mod fs_counts;
mod probe;

pub use probe::get_packages_breakdown;

#[cfg(test)]
use crate::info::platform::shared::packages::{
    PACKAGE_CHECK_TIMEOUT, PackageCheck, format_package_count,
};
#[cfg(test)]
use checks::{APK_CMD, CHECKS, DPKG_CMD, SNAP_CMD};
#[cfg(test)]
use db::snapd_running;
#[cfg(test)]
use fs_counts::{count_dirs, count_lines_with_prefix};

#[cfg(test)]
mod tests;
