mod model;
mod parsers;
mod runner;

pub use model::PACKAGE_CHECK_TIMEOUT;
#[cfg(target_os = "linux")]
pub use model::PackageCheck;
#[cfg(target_os = "linux")]
pub use model::SNAP_CHECK_TIMEOUT;
#[cfg(any(target_os = "macos", test))]
pub use parsers::count_brew_output;
#[cfg(any(target_os = "windows", test))]
pub use parsers::{count_scoop_output, count_winget_output};
#[allow(unused_imports)]
pub use runner::{format_package_count, packages_info_from_breakdown, run_package_check_stdout};
#[cfg(target_os = "linux")]
#[allow(unused_imports)]
pub use runner::{run_package_check_with_timeout, run_package_checks};

#[cfg(test)]
mod tests;
