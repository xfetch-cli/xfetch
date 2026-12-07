use crate::addons::catalog::CatalogEntry;
use crate::addons::model::AddonKind;
use semver::Version;

pub(super) fn installed_names(kind: AddonKind) -> Result<Vec<String>, String> {
    let entries = match kind {
        AddonKind::Plugin => crate::plugins::list_plugins()
            .map(|entries| entries.into_iter().map(|(name, _)| name).collect())?,
        AddonKind::Effect => crate::effects::list_effects()
            .map(|entries| entries.into_iter().map(|(name, _)| name).collect())?,
        AddonKind::Extension => crate::extensions::list_extensions()
            .map(|entries| entries.into_iter().map(|(name, _)| name).collect())?,
        AddonKind::Command => crate::commands::list_commands()
            .map(|entries| entries.into_iter().map(|(name, _)| name).collect())?,
        AddonKind::Layer => crate::layers::list_layers()
            .map(|entries| entries.into_iter().map(|(name, _)| name).collect())?,
    };
    Ok(entries)
}

pub(super) fn installed_manifest_version(kind: AddonKind, name: &str) -> Option<String> {
    let path = kind.installed_path(name)?;
    if !crate::wasm::is_wasm_file(&path) {
        return None;
    }
    crate::wasm::manifest::load(&path)
        .ok()
        .and_then(|loaded| loaded.manifest.version)
}

pub(crate) fn is_newer(installed: Option<&str>, available: Option<&str>) -> bool {
    let Some(available) = available else {
        return false;
    };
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

pub(super) fn meets_min_core(entry: &CatalogEntry) -> bool {
    let Some(minimum) = entry.min_xfetch_version.as_deref() else {
        return true;
    };
    let (Ok(current), Ok(minimum)) = (
        Version::parse(env!("CARGO_PKG_VERSION")),
        Version::parse(minimum.trim_start_matches('v')),
    ) else {
        return true;
    };
    current >= minimum
}

pub(super) fn title(kind: AddonKind) -> &'static str {
    match kind {
        AddonKind::Plugin => "Plugin",
        AddonKind::Effect => "Effect",
        AddonKind::Extension => "Extension",
        AddonKind::Command => "Command",
        AddonKind::Layer => "Layer",
    }
}
