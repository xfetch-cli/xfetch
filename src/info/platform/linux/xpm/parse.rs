//! Parsing helpers for package database entries.

use std::path::Path;

pub(super) const PACMAN_DESC_FILE: &str = "desc";
pub(super) const PACMAN_NAME_TAG: &str = "%NAME%";
pub(super) const VERSION_FILE: &str = "version";
pub(super) const ORIGIN_FILE: &str = "origin";

pub(super) fn pacman_desc_name(pkg_dir: &Path) -> Option<String> {
    let desc = std::fs::read_to_string(pkg_dir.join(PACMAN_DESC_FILE)).ok()?;
    let mut lines = desc.lines();

    while let Some(line) = lines.next() {
        if line.trim() == PACMAN_NAME_TAG {
            return lines
                .next()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_string);
        }
    }

    None
}

pub(super) fn is_dot_entry(name: &std::ffi::OsStr) -> bool {
    name.to_str().is_some_and(|name| name.starts_with('.'))
}
