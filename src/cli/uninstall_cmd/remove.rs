use crate::error::XFetchError;
use std::path::{Path, PathBuf};

pub(super) fn purge_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    dirs.push(crate::config::config_dir().join("xfetch"));
    if let Some(cache) = dirs::cache_dir() {
        dirs.push(cache.join("xfetch"));
    }
    if let Some(data) = dirs::data_dir() {
        dirs.push(data.join("xfetch"));
    }
    dirs
}

pub(super) fn backup_path(path: &Path) -> PathBuf {
    path.with_file_name(format!(
        "{}.bak",
        path.file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("xfetch")
    ))
}

#[cfg(unix)]
pub(super) fn remove_binary(path: &Path) -> Result<(), XFetchError> {
    std::fs::remove_file(path)
        .map_err(|err| XFetchError::Fatal(format!("cannot remove '{}': {}", path.display(), err)))
}

#[cfg(windows)]
pub(super) fn remove_binary(path: &Path) -> Result<(), XFetchError> {
    let command = format!(
        "ping 127.0.0.1 -n 3 >NUL & del /F /Q \"{}\"",
        path.display()
    );
    std::process::Command::new("cmd")
        .args(["/C", &command])
        .spawn()
        .map(|_| ())
        .map_err(|err| XFetchError::Fatal(format!("cannot schedule removal: {err}")))
}

#[cfg(not(any(unix, windows)))]
pub(super) fn remove_binary(path: &Path) -> Result<(), XFetchError> {
    std::fs::remove_file(path)
        .map_err(|err| XFetchError::Fatal(format!("cannot remove '{}': {}", path.display(), err)))
}
