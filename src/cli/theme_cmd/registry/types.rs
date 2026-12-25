use serde::{Deserialize, Serialize};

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
