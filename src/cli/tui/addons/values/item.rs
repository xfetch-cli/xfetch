use super::super::*;

pub(in crate::cli::tui::addons) fn addon_item(
    kind: AddonKind,
    name: String,
    path: &std::path::Path,
    config: &Config,
) -> AddonItem {
    let entry = AddonEntry::load(kind, &name, path, config);
    AddonItem {
        name,
        kind: entry.manifest_kind().to_string(),
        description: entry.description().map(str::to_string),
    }
}
