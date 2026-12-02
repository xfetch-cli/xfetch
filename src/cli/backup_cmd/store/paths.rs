use super::meta::collect_meta;
use super::time::now_unix;
use crate::cli::backup_cmd::{BACKUP_PREFIX, default_backup_dir};
use crate::error::XFetchError;
use std::fs;
use std::path::{Path, PathBuf};

pub(super) fn backup_target(
    output: Option<&str>,
    prefix: &str,
    compress: bool,
    encrypt: bool,
) -> Result<PathBuf, XFetchError> {
    let created = now_unix();
    let extension = if encrypt {
        if compress {
            ".json.gz.age"
        } else {
            ".json.age"
        }
    } else if compress {
        ".json.gz"
    } else {
        ".json"
    };
    match output {
        Some(value) => {
            let path = expand_path(value);
            if path.is_dir() || value.ends_with('/') || value.ends_with(std::path::MAIN_SEPARATOR) {
                fs::create_dir_all(&path).map_err(|err| {
                    XFetchError::Config(format!("cannot create '{}': {}", path.display(), err))
                })?;
                Ok(unique_path(&path, prefix, created, extension))
            } else {
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent).map_err(|err| {
                        XFetchError::Config(format!(
                            "cannot create '{}': {}",
                            parent.display(),
                            err
                        ))
                    })?;
                }
                Ok(path)
            }
        }
        None => {
            let dir = default_backup_dir();
            fs::create_dir_all(&dir).map_err(|err| {
                XFetchError::Config(format!("cannot create '{}': {}", dir.display(), err))
            })?;
            Ok(unique_path(&dir, prefix, created, extension))
        }
    }
}

fn unique_path(dir: &Path, prefix: &str, created: u64, extension: &str) -> PathBuf {
    let mut candidate = dir.join(format!("{prefix}{created}{extension}"));
    let mut counter = 1;
    while candidate.exists() {
        candidate = dir.join(format!("{prefix}{created}-{counter}{extension}"));
        counter += 1;
    }
    candidate
}

pub(crate) fn latest_backup() -> Result<PathBuf, XFetchError> {
    latest_in_dir(&default_backup_dir())
}

pub(crate) fn latest_in_dir(dir: &Path) -> Result<PathBuf, XFetchError> {
    let mut metas = collect_meta(dir)?;
    metas.retain(|meta| {
        meta.path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with(BACKUP_PREFIX))
    });
    metas.sort_by_key(|meta| std::cmp::Reverse((meta.created_unix_ms, meta.created_unix)));
    metas
        .into_iter()
        .next()
        .map(|meta| meta.path)
        .ok_or_else(|| XFetchError::NotFound(format!("no backups found in '{}'", dir.display())))
}

pub(crate) fn resolve_relative(base: Option<&Path>, value: &str) -> PathBuf {
    let expanded = expand_path(value);
    if expanded.is_absolute() {
        return expanded;
    }
    if let Some(base) = base {
        let candidate = base.join(&expanded);
        if candidate.exists() {
            return candidate;
        }
    }
    expanded
}

pub(crate) fn expand_path(value: &str) -> PathBuf {
    if value == "~" {
        return dirs::home_dir().unwrap_or_else(|| PathBuf::from(value));
    }
    if let Some(rest) = value.strip_prefix("~/")
        && let Some(home) = dirs::home_dir()
    {
        return home.join(rest);
    }
    PathBuf::from(value)
}
