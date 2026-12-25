use crate::cli::backup_cmd::{expand_path, latest_backup, latest_in_dir};
use crate::error::XFetchError;
use std::path::{Path, PathBuf};

pub(super) fn backup_path(from: Option<String>) -> Result<PathBuf, XFetchError> {
    match from {
        Some(value) => {
            let path = expand_path(&value);
            if path.is_dir() {
                latest_in_dir(&path)
            } else {
                Ok(path)
            }
        }
        None => latest_backup(),
    }
}

pub(super) fn backup_original_root(config_path: &str) -> PathBuf {
    let parent = Path::new(config_path)
        .parent()
        .unwrap_or_else(|| Path::new(""));
    normalize_lexical(parent).unwrap_or_default()
}

pub(super) fn absolute_restore_root(value: &str) -> Result<PathBuf, XFetchError> {
    let path = normalize_lexical(&expand_path(value))
        .ok_or_else(|| XFetchError::Config(format!("invalid restore root '{}'", value)))?;
    if path.is_absolute() {
        return Ok(path);
    }
    std::env::current_dir()
        .map(|cwd| cwd.join(path))
        .map_err(|err| XFetchError::Config(format!("cannot resolve the restore root: {err}")))
}

/// Normalizes `.`/`..` lexically. Returns `None` when `..` escapes the root
/// (or a relative path climbs above its starting point).
pub(super) fn normalize_lexical(path: &Path) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::Prefix(prefix) => out.push(prefix.as_os_str()),
            std::path::Component::RootDir => out.push(component.as_os_str()),
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                if !out.pop() {
                    return None;
                }
            }
            std::path::Component::Normal(name) => out.push(name),
        }
    }
    Some(out)
}

pub(super) fn normalize_restore_path(value: &str) -> Result<PathBuf, XFetchError> {
    normalize_lexical(Path::new(value))
        .ok_or_else(|| XFetchError::Config(format!("refusing to restore unsafe path '{}'", value)))
}

pub(super) fn sanitize_relative_restore_path(path: &Path) -> Result<PathBuf, XFetchError> {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::Normal(name) => out.push(name),
            _ => {
                return Err(XFetchError::Config(format!(
                    "refusing to restore '{}': it contains an unsafe path component",
                    path.display()
                )));
            }
        }
    }
    if out.as_os_str().is_empty() {
        return Err(XFetchError::Config(
            "refusing to restore an empty path".to_string(),
        ));
    }
    Ok(out)
}
