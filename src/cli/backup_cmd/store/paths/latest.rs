use super::super::meta::collect_meta;
use crate::cli::backup_cmd::{BACKUP_PREFIX, default_backup_dir};
use crate::error::XFetchError;
use std::path::{Path, PathBuf};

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
