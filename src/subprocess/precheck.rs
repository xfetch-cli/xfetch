#[cfg(unix)]
use std::path::Path;

/// True for WSL-style Windows mounts (`/mnt/c`, `/mnt/d`, ...): execvp stats
/// every PATH entry when spawning, and stat()ing those 9p/drvfs mounts is
/// orders of magnitude slower than native directories — with no `pacman` or
/// `lspci` installed, a failed spawn can burn hundreds of milliseconds.
#[cfg(unix)]
pub(super) fn is_windows_mount(dir: &Path) -> bool {
    let Some(rest) = dir.strip_prefix("/mnt/").ok() else {
        return false;
    };
    matches!(
        rest.components().next().map(|c| c.as_os_str().to_str()),
        Some(Some(s)) if s.len() == 1 && s.as_bytes()[0].is_ascii_alphabetic()
    )
}

/// Whether `cmd` is reachable through PATH ignoring WSL Windows mounts, the
/// cheap way: spawn would pay the execvp search cost just to fail. Semantics
/// match execvp for the remaining entries, so skipping is always safe.
#[cfg(unix)]
pub(super) fn binary_reachable(cmd: &str) -> bool {
    match std::env::var_os("PATH") {
        // Let execvp use its own default search when PATH is not set.
        None => true,
        Some(path) => std::env::split_paths(&path)
            .filter(|d| !is_windows_mount(d))
            .any(|d| d.join(cmd).is_file()),
    }
}
