use super::super::time::now_unix;
use super::resolve::expand_path;
use crate::cli::backup_cmd::default_backup_dir;
use crate::error::XFetchError;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn backup_target(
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
