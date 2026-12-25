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
#[cfg(target_os = "linux")]
#[derive(Clone)]
pub struct PackageCheck<'a> {
    pub binary: &'a str,
    pub args: &'a [&'a str],
    pub timeout: Duration,
    pub label: &'a str,
}

pub const PACKAGE_CHECK_TIMEOUT: Duration = Duration::from_secs(10);
#[cfg(target_os = "linux")]
pub const SNAP_CHECK_TIMEOUT: Duration = Duration::from_secs(3);
