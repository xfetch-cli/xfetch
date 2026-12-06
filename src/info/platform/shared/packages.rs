use super::commands::run_cmd_with_timeout;
#[cfg(any(target_os = "linux", target_os = "android"))]
use std::thread;
use std::time::Duration;

/// A package-manager probe: executable, arguments, its own timeout and the
/// display label.
///
/// `label` is what appears in the package count and can differ from `binary`,
/// so one tool can report two sets (e.g. Arch's AUR count runs `pacman -Qm`
/// but is labeled `aur`). Timeouts are per command so each platform tunes its
/// probes independently (e.g. `snap` gets a short timeout because it hangs
/// forever when the snapd daemon is not running). Used by the Linux runner;
/// macOS and Windows keep their own.
#[cfg(any(target_os = "linux", target_os = "android"))]
#[derive(Clone)]
pub struct PackageCheck<'a> {
    pub binary: &'a str,
    pub args: &'a [&'a str],
    pub timeout: Duration,
    pub label: &'a str,
}

pub const PACKAGE_CHECK_TIMEOUT: Duration = Duration::from_secs(10);
#[cfg(any(target_os = "linux", target_os = "android"))]
pub const SNAP_CHECK_TIMEOUT: Duration = Duration::from_secs(3);

/// Runs a package probe and returns its stdout when the command succeeds.
/// Per-OS counters parse this raw output (e.g. choco's summary line,
/// winget's table header, brew's notices) instead of naively counting lines.
pub fn run_package_check_stdout(cmd: &str, args: &[&str], timeout: Duration) -> Option<String> {
    run_cmd_with_timeout(cmd, args, timeout)
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
}

#[cfg(any(target_os = "linux", target_os = "android"))]
pub fn run_package_check_with_timeout(check: &PackageCheck<'_>) -> Option<usize> {
    run_package_check_stdout(check.binary, check.args, check.timeout).map(|out| out.lines().count())
}

/// Parsers for package-manager output. They are pure text logic so they live
/// here (testable on any platform via `cfg(test)`); each OS folder decides
/// which commands to run and maps them to the matching parser.
///
/// `scoop list` prints a header block ("Installed apps:", "Name Version ...",
/// a dashes row) before the actual apps — counts "name version ..." rows.
#[cfg(any(target_os = "windows", test))]
pub fn count_scoop_output(stdout: &str) -> usize {
    stdout
        .lines()
        .filter(|line| {
            let tokens: Vec<&str> = line.split_whitespace().collect();
            tokens.len() >= 2
                && tokens[0] != "Name"
                && tokens[0] != "Installed"
                && !tokens[0].chars().all(|c| c == '-')
        })
        .count()
}

/// Localized "no results" messages winget prints instead of a table when the
/// list is empty (e.g. "No installed package found matching input criteria.").
/// These end with a period and never look like a "Name Id Version" row.
#[cfg(any(target_os = "windows", test))]
fn is_winget_no_results(line: &str) -> bool {
    let l = line.to_lowercase();
    l.contains("found matching")
        || l.contains("no installed package")
        || l.contains("se encontr")
        || l.contains("aucun")
        || l.contains("keine")
        || l.contains("nenhum")
        || l.contains("не найдено")
        || l.contains("не установлено")
        || l.trim_end().ends_with('.')
}

/// A line that looks like an actual `winget list` table row.
#[cfg(any(target_os = "windows", test))]
fn is_winget_row(line: &str) -> bool {
    line.split_whitespace().count() >= 2 && !is_winget_no_results(line)
}

/// `winget list --source winget` prints a table: header row (localized:
/// "Name"/"Nombre"/...), a dashes separator, then the actual entries. Only
/// rows after the separator count; when no separator is present (older
/// winget), the first line is treated as the header. Localized "no results"
/// messages are never counted as rows.
#[cfg(any(target_os = "windows", test))]
pub fn count_winget_output(stdout: &str) -> usize {
    let lines: Vec<&str> = stdout
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    if let Some(idx) = lines.iter().position(|l| l.chars().all(|c| c == '-')) {
        lines[idx + 1..].iter().filter(|l| is_winget_row(l)).count()
    } else {
        lines.iter().skip(1).filter(|l| is_winget_row(l)).count()
    }
}

/// `brew list --formula` output — counts package names, ignoring empty lines,
/// `==> ...` notices and any header/whitespace noise Homebrew may emit.
#[cfg(any(target_os = "macos", test))]
pub fn count_brew_output(stdout: &str) -> usize {
    stdout
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("==>") && !l.contains(char::is_whitespace))
        .count()
}

pub fn format_package_count(count: usize, cmd: &str) -> String {
    format!("{} ({})", count, cmd)
}

#[cfg(any(target_os = "linux", target_os = "android"))]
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

#[cfg(test)]
mod tests;
