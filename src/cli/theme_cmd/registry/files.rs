use crate::config::default_themes_dir;
use crate::error::XFetchError;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::types::{ThemeEntry, ThemeIndex, ThemeMeta};

pub(crate) fn find_entry<'a>(
    index: &'a ThemeIndex,
    name: &str,
) -> Result<&'a ThemeEntry, XFetchError> {
    index
        .themes
        .iter()
        .find(|entry| entry.name.eq_ignore_ascii_case(name))
        .ok_or_else(|| {
            XFetchError::NotFound(format!("theme '{}' was not found in the registry", name))
        })
}

pub(crate) fn theme_path(name: &str) -> PathBuf {
    default_themes_dir().join(format!("{name}.jsonc"))
}

fn meta_path(name: &str) -> PathBuf {
    default_themes_dir().join(format!(".{name}.xfetch-meta.json"))
}

pub(crate) fn read_meta(name: &str) -> Option<ThemeMeta> {
    let text = fs::read_to_string(meta_path(name)).ok()?;
    serde_json::from_str(&text).ok()
}

pub(crate) fn write_meta(entry: &ThemeEntry) -> Result<(), String> {
    let meta = ThemeMeta {
        version: entry.version.clone(),
        source: entry.source.clone(),
        installed_unix: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or(0),
    };
    let text = serde_json::to_string_pretty(&meta)
        .map_err(|err| format!("cannot serialize theme metadata: {err}"))?;
    let path = meta_path(&entry.name);
    crate::atomic_fs::write_atomic(&path, text.as_bytes())
        .map_err(|err| format!("cannot write '{}': {}", path.display(), err))
}

pub(crate) fn write_theme(path: &Path, content: &str) -> Result<(), XFetchError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| {
            XFetchError::Config(format!("cannot create '{}': {}", parent.display(), err))
        })?;
    }
    crate::atomic_fs::write_atomic(path, content.as_bytes())
        .map_err(|err| XFetchError::Config(format!("cannot write '{}': {}", path.display(), err)))
}
