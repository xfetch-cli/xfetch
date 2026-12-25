use crate::config::parse_jsonc_str_strict;
use crate::error::XFetchError;
use crate::runtime;
use crate::themes::policy;

use super::http::fetch_text;
use super::types::{ThemeEntry, ThemeIndex};

const THEMES_INDEX: &str = "https://raw.githubusercontent.com/xfetch-cli/themes/main/index.json";
const THEME_INDEX_LIMIT: usize = 4 * 1024 * 1024;
const THEME_FILE_LIMIT: usize = 1024 * 1024;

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
