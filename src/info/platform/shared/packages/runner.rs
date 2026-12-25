use super::super::commands::run_cmd_with_timeout;
#[cfg(target_os = "linux")]
use super::model::PackageCheck;
#[cfg(target_os = "linux")]
use std::thread;
use std::time::Duration;

/// Runs a package probe and returns its stdout when the command succeeds.
/// Per-OS counters parse this raw output (e.g. choco's summary line,
/// winget's table header, brew's notices) instead of naively counting lines.
pub fn run_package_check_stdout(cmd: &str, args: &[&str], timeout: Duration) -> Option<String> {
    run_cmd_with_timeout(cmd, args, timeout)
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
}

#[cfg(target_os = "linux")]
pub fn run_package_check_with_timeout(check: &PackageCheck<'_>) -> Option<usize> {
    run_package_check_stdout(check.binary, check.args, check.timeout).map(|out| out.lines().count())
}

pub fn format_package_count(count: usize, cmd: &str) -> String {
    format!("{} ({})", count, cmd)
}

#[cfg(target_os = "linux")]
pub fn run_package_checks(checks: &[PackageCheck]) -> Vec<(String, String)> {
    thread::scope(|s| {
        let handles: Vec<_> = checks
            .iter()
            .map(|check| {
                s.spawn(move || {
                    run_package_check_with_timeout(check).map(|c| {
                        (
                            check.label.to_string(),
                            format_package_count(c, check.label),
                        )
                    })
                })
            })
            .collect();
        handles.into_iter().filter_map(|h| h.join().ok()?).collect()
    })
}

pub fn packages_info_from_breakdown(breakdown: &[(String, String)]) -> String {
    if breakdown.is_empty() {
        crate::info::unknown()
    } else {
        breakdown
            .iter()
            .map(|(_, v)| v.as_str())
            .collect::<Vec<_>>()
            .join(" + ")
    }
}
