use std::path::PathBuf;

use super::constants::{CACHE_DIR_NAME, CACHE_FILE, LOCK_FILE};

/// Windows Known Folder lookups are slow on every fresh process; `%LOCALAPPDATA%`
/// resolves to the same `FOLDERID_LocalAppData` folder, so prefer the env var
/// and only fall back to `dirs` when it is absent.
#[cfg(windows)]
fn platform_cache_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(dirs::cache_dir)
}

#[cfg(not(windows))]
fn platform_cache_dir() -> Option<PathBuf> {
    dirs::cache_dir()
}

#[cfg(windows)]
fn platform_config_dir() -> Option<PathBuf> {
    std::env::var_os("APPDATA")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(dirs::config_dir)
}

#[cfg(not(windows))]
fn platform_config_dir() -> Option<PathBuf> {
    dirs::config_dir()
}

pub(super) fn cache_dir() -> PathBuf {
    platform_cache_dir()
        .or_else(platform_config_dir)
        .unwrap_or_else(|| PathBuf::from("."))
        .join(CACHE_DIR_NAME)
}

pub(super) fn cache_path() -> PathBuf {
    cache_dir().join(CACHE_FILE)
}

pub(super) fn lock_path() -> PathBuf {
    cache_dir().join(LOCK_FILE)
}
