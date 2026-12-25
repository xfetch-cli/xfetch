use crate::addons::model::AddonKind;

use super::entry::CatalogEntry;
use super::layer::{find_layer, layer_entries};
use super::source::load;

/// Fetches the catalog for `kind` and filters it by `query`.
pub fn search(kind: AddonKind, query: &str) -> Result<Vec<CatalogEntry>, String> {
    Ok(entries_for(kind)?
        .into_iter()
        .filter(|entry| entry.matches(query))
        .collect())
}

/// Returns every entry in the catalog for `kind`.
pub fn all(kind: AddonKind) -> Result<Vec<CatalogEntry>, String> {
    entries_for(kind)
}

/// Finds one catalog entry by its package name or install name.
pub fn find(kind: AddonKind, name: &str) -> Result<Option<CatalogEntry>, String> {
    if kind == AddonKind::Layer {
        return find_layer(name);
    }
    Ok(load(kind)?
        .entries
        .into_iter()
        .filter(|entry| entry_matches_kind(kind, entry))
        .find(|entry| entry.name == name || entry.install_name() == name))
}

fn entries_for(kind: AddonKind) -> Result<Vec<CatalogEntry>, String> {
    if kind == AddonKind::Layer {
        return layer_entries();
    }
    Ok(load(kind)?
        .entries
        .into_iter()
        .filter(|entry| entry_matches_kind(kind, entry))
        .collect())
}

pub(super) fn entry_matches_kind(kind: AddonKind, entry: &CatalogEntry) -> bool {
    match kind {
        AddonKind::Layer => entry.kind.as_deref() == Some("layer"),
        AddonKind::Command => entry.kind.as_deref() != Some("layer"),
        _ => true,
    }
}
