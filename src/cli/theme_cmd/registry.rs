use crate::config::{default_themes_dir, parse_jsonc_str_strict};
use crate::error::XFetchError;
use crate::runtime;
use crate::themes::policy;
use semver::Version;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const THEMES_INDEX: &str = "https://raw.githubusercontent.com/xfetch-cli/themes/main/index.json";
const THEME_INDEX_LIMIT: usize = 4 * 1024 * 1024;
const THEME_FILE_LIMIT: usize = 1024 * 1024;

#[derive(Debug, Deserialize)]
pub(crate) struct ThemeIndex {
    #[serde(default)]
    pub(crate) registry: String,
    pub(crate) themes: Vec<ThemeEntry>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub(crate) struct ThemeEntry {
    pub(crate) name: String,
    #[serde(default)]
    pub(crate) author: String,
    #[serde(default)]
    pub(crate) version: String,
    #[serde(default)]
    pub(crate) description: String,
    #[serde(default)]
    pub(crate) layout: Option<String>,
    #[serde(default)]
    pub(crate) palette_style: Option<String>,
    #[serde(default)]
    pub(crate) tags: Vec<String>,
    #[serde(default)]
    pub(crate) source: String,
    #[serde(default)]
    pub(crate) screenshot: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct ThemeMeta {
    pub(crate) version: String,
    pub(crate) source: String,
    pub(crate) installed_unix: u64,
}

pub(crate) fn fetch_index() -> Result<ThemeIndex, XFetchError> {
    if runtime::offline() {
        return Err(XFetchError::Network(
            "network access is disabled by --offline".to_string(),
        ));
    }
    let source = std::env::var("XFETCH_THEME_INDEX").unwrap_or_else(|_| THEMES_INDEX.to_string());
    let text = fetch_text(&source, THEME_INDEX_LIMIT).map_err(XFetchError::Network)?;
    let index: ThemeIndex = serde_json::from_str(&text)
        .map_err(|err| XFetchError::Network(format!("invalid theme index: {err}")))?;
    for entry in &index.themes {
        policy::validate_name(&entry.name).map_err(|err| {
            XFetchError::Network(format!("invalid theme entry in '{}': {err}", source))
        })?;
    }
    Ok(index)
}

pub(crate) fn fetch_theme(index: &ThemeIndex, entry: &ThemeEntry) -> Result<String, XFetchError> {
    if runtime::offline() {
        return Err(XFetchError::Network(
            "network access is disabled by --offline".to_string(),
        ));
    }
    let source = if entry.source.starts_with("http://") || entry.source.starts_with("https://") {
        entry.source.clone()
    } else {
        format!("{}/{}", index.registry.trim_end_matches('/'), entry.source)
    };
    let content = fetch_text(&source, THEME_FILE_LIMIT).map_err(XFetchError::Network)?;
    validate_theme(&content)?;
    Ok(content)
}

pub(crate) fn validate_theme(content: &str) -> Result<(), XFetchError> {
    let value = parse_jsonc_str_strict(content).map_err(XFetchError::Config)?;
    policy::validate(&value).map_err(XFetchError::Config)
}

fn fetch_text(url: &str, limit: usize) -> Result<String, String> {
    crate::net::require_secure_url(url)?;
    let mut response = ureq::get(url)
        .config()
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .call()
        .map_err(|err| format!("failed to fetch '{}': {err}", url))?;
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(format!("failed to fetch '{}': HTTP {status}", url));
    }
    response
        .body_mut()
        .with_config()
        .limit(limit as u64)
        .read_to_string()
        .map_err(|err| format!("failed to read '{}': {err}", url))
}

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

pub(crate) fn version_newer(installed: Option<&str>, available: &str) -> bool {
    let Some(installed) = installed else {
        return true;
    };
    match (
        Version::parse(installed.trim_start_matches('v')),
        Version::parse(available.trim_start_matches('v')),
    ) {
        (Ok(installed), Ok(available)) => available > installed,
        _ => installed != available,
    }
}
