use crate::addons::model::AddonKind;

use super::document::CatalogRoute;
use super::entry::CatalogEntry;
use super::query::entry_matches_kind;
use super::source::{load, load_source};

pub(super) fn layer_entries() -> Result<Vec<CatalogEntry>, String> {
    let central = load(AddonKind::Layer)?;
    if central.routes.is_empty() {
        return Ok(central
            .entries
            .into_iter()
            .filter(|entry| entry_matches_kind(AddonKind::Layer, entry))
            .collect());
    }

    let mut entries = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for route in &central.routes {
        let Some(index) = route.index.as_deref() else {
            crate::runtime::warn(format!(
                "Layer route '{}' has no index; skipped.",
                route.category
            ));
            continue;
        };
        let catalog = match load_source(index) {
            Ok(catalog) => catalog,
            Err(err) => {
                crate::runtime::warn(format!("Layer route '{}' skipped: {}", route.category, err));
                continue;
            }
        };
        for mut entry in catalog.entries {
            if !entry_matches_kind(AddonKind::Layer, &entry) {
                continue;
            }
            apply_route(route, &mut entry);
            if !seen.insert(entry.name.clone()) {
                return Err(format!(
                    "Duplicate layer '{}' across catalog routes.",
                    entry.name
                ));
            }
            entries.push(entry);
        }
    }
    Ok(entries)
}

pub(super) fn find_layer(name: &str) -> Result<Option<CatalogEntry>, String> {
    let central = load(AddonKind::Layer)?;
    if central.routes.is_empty() {
        return Ok(central
            .entries
            .into_iter()
            .filter(|entry| entry_matches_kind(AddonKind::Layer, entry))
            .find(|entry| entry.name == name || entry.install_name() == name));
    }

    for route in &central.routes {
        let Some(index) = route.index.as_deref() else {
            continue;
        };
        let catalog = match load_source(index) {
            Ok(catalog) => catalog,
            Err(err) => {
                crate::runtime::warn(format!("Layer route '{}' skipped: {}", route.category, err));
                continue;
            }
        };
        if let Some(mut entry) = catalog
            .entries
            .into_iter()
            .filter(|entry| entry_matches_kind(AddonKind::Layer, entry))
            .find(|entry| entry.name == name || entry.install_name() == name)
        {
            apply_route(route, &mut entry);
            return Ok(Some(entry));
        }
    }
    Ok(None)
}

pub(super) fn apply_route(route: &CatalogRoute, entry: &mut CatalogEntry) {
    if entry.category.is_none() {
        entry.category = Some(route.category.clone());
    }
    if entry.repo.is_none() {
        entry.repo = route.repo.clone();
    }
}
