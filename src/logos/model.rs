use std::collections::HashMap;

use serde::Deserialize;

use super::constants::{LOGOS_BASE_URL, LOGOS_URL_ENV};

pub(super) fn logos_base_url() -> String {
    std::env::var(LOGOS_URL_ENV).unwrap_or_else(|_| LOGOS_BASE_URL.to_string())
}

#[derive(Debug, Deserialize)]
pub struct LogoIndex {
    pub defaults: HashMap<String, String>,
    pub logos: Vec<LogoEntry>,
}

#[derive(Debug, Deserialize, PartialEq)]
pub struct LogoEntry {
    pub id: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    pub file: String,
}

fn entry_matches(entry: &LogoEntry, key: &str) -> bool {
    entry.id.eq_ignore_ascii_case(key) || entry.aliases.iter().any(|a| a.eq_ignore_ascii_case(key))
}

/// Resolves the catalog entry: exact `ID` first, then each `ID_LIKE` token in
/// order. `None` when nothing matches.
pub fn resolve_entry<'a>(
    index: &'a LogoIndex,
    id: &str,
    id_like: &[String],
) -> Option<&'a LogoEntry> {
    index
        .logos
        .iter()
        .find(|e| entry_matches(e, id))
        .or_else(|| {
            id_like
                .iter()
                .find_map(|like| index.logos.iter().find(|e| entry_matches(e, like)))
        })
}

pub fn find_entry<'a>(index: &'a LogoIndex, name: &str) -> Option<&'a LogoEntry> {
    index.logos.iter().find(|entry| entry_matches(entry, name))
}
