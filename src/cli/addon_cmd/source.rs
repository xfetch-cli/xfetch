use crate::addons;
use crate::addons::catalog::CatalogEntry;
use crate::addons::model::AddonKind;

pub(crate) fn is_url(value: &str) -> bool {
    value.starts_with("http://") || value.starts_with("https://")
}

pub(super) fn detect_source(
    kind: AddonKind,
    path: &str,
    installed: &str,
    direct: bool,
) -> &'static str {
    if direct {
        if is_url(path) { "url" } else { "local" }
    } else if is_url(path) {
        "url"
    } else if std::path::Path::new(path).exists() {
        "local"
    } else if addons::catalog::find(kind, installed)
        .ok()
        .flatten()
        .is_some()
    {
        "catalog"
    } else {
        "repo"
    }
}

pub(super) fn catalog_entry(
    kind: AddonKind,
    source: &str,
    installed: &str,
) -> Option<CatalogEntry> {
    if source == "catalog" {
        addons::catalog::find(kind, installed).ok().flatten()
    } else {
        None
    }
}
