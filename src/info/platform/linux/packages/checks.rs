use crate::info::platform::shared::packages::{
    PACKAGE_CHECK_TIMEOUT, PackageCheck, SNAP_CHECK_TIMEOUT,
};

pub(super) const PACMAN_CMD: &str = "pacman";
pub(super) const AUR_LABEL: &str = "aur";
pub(super) const DPKG_CMD: &str = "dpkg";
pub(super) const RPM_CMD: &str = "rpm";
pub(super) const FLATPAK_CMD: &str = "flatpak";
pub(super) const SNAP_CMD: &str = "snap";
pub(super) const APK_CMD: &str = "apk";
pub(super) const NIX_ENV_CMD: &str = "nix-env";
pub(super) const XBPS_CMD: &str = "xbps-query";
pub(super) const PORTAGE_LABEL: &str = "portage";

/// `snap` gets a short timeout: when snapd is not running, `snap list` blocks
/// forever on the snapd socket instead of failing.
///
/// On Arch, `pacman -Qn` lists packages found in the sync databases (official)
/// and `pacman -Qm` lists foreign packages (AUR and manual installs); running
/// `pacman -Qq` plus a helper (`yay -Qq` / `paru -Qq`) would double- or
/// triple-count the same set, since every AUR install goes through pacman.
/// `portage` (Gentoo) is database-only, so it needs no probe arguments.
pub(super) const CHECKS: &[PackageCheck] = &[
    PackageCheck {
        binary: PACMAN_CMD,
        args: &["-Qn"],
        timeout: PACKAGE_CHECK_TIMEOUT,
        label: PACMAN_CMD,
    },
    PackageCheck {
        binary: PACMAN_CMD,
        args: &["-Qm"],
        timeout: PACKAGE_CHECK_TIMEOUT,
        label: AUR_LABEL,
    },
    PackageCheck {
        binary: DPKG_CMD,
        args: &["--get-selections"],
        timeout: PACKAGE_CHECK_TIMEOUT,
        label: DPKG_CMD,
    },
    PackageCheck {
        binary: RPM_CMD,
        args: &["-qa"],
        timeout: PACKAGE_CHECK_TIMEOUT,
        label: RPM_CMD,
    },
    PackageCheck {
        binary: FLATPAK_CMD,
        args: &["list", "--app"],
        timeout: PACKAGE_CHECK_TIMEOUT,
        label: FLATPAK_CMD,
    },
    PackageCheck {
        binary: SNAP_CMD,
        args: &["list"],
        timeout: SNAP_CHECK_TIMEOUT,
        label: SNAP_CMD,
    },
    PackageCheck {
        binary: APK_CMD,
        args: &["info"],
        timeout: PACKAGE_CHECK_TIMEOUT,
        label: APK_CMD,
    },
    PackageCheck {
        binary: NIX_ENV_CMD,
        args: &["-q"],
        timeout: PACKAGE_CHECK_TIMEOUT,
        label: NIX_ENV_CMD,
    },
    PackageCheck {
        binary: XBPS_CMD,
        args: &["-l"],
        timeout: PACKAGE_CHECK_TIMEOUT,
        label: XBPS_CMD,
    },
    PackageCheck {
        binary: PORTAGE_LABEL,
        args: &[],
        timeout: PACKAGE_CHECK_TIMEOUT,
        label: PORTAGE_LABEL,
    },
];
