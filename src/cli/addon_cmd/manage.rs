use crate::addons::model::{AddonEntry, AddonKind};
use crate::addons::{self, catalog};
use crate::cli::output;
use crate::cli::output::{print_addon_info_json, print_addon_list_json};
use crate::config::Config;
use crate::effects::{list_effects, remove_effect};
use crate::error::XFetchError;
use crate::extensions::{list_extensions, remove_extension};
use crate::plugins::{list_plugins, remove_plugin};
use crate::runtime;

pub(super) fn list(
    kind: AddonKind,
    verbose: bool,
    json: bool,
    config: &dyn Fn() -> Config,
) -> Result<(), XFetchError> {
    let installed = list_installed(kind)?;
    let config = config();
    let entries = installed
        .into_iter()
        .map(|(name, path)| AddonEntry::load(kind, &name, &path, &config))
        .collect::<Vec<_>>();
    if json {
        print_addon_list_json(kind, &entries)
    } else {
        addons::report::print_list(kind, &entries, verbose);
        Ok(())
    }
}

pub(super) fn info(
    kind: AddonKind,
    name: &str,
    json: bool,
    config: &dyn Fn() -> Config,
) -> Result<(), XFetchError> {
    let path = find_installed(kind, name).ok_or_else(|| {
        XFetchError::NotFound(format!("{} '{}' is not installed.", kind.label(), name))
    })?;
    let config = config();
    let entry = AddonEntry::load(kind, name, &path, &config);
    if json {
        print_addon_info_json(&entry)
    } else {
        addons::report::print_info(&entry);
        Ok(())
    }
}

pub(super) fn search(kind: AddonKind, query: Option<&str>, json: bool) -> Result<(), XFetchError> {
    catalog::print_search(kind, query, json).map_err(XFetchError::Network)
}

pub(super) fn remove(kind: AddonKind, name: &str, json: bool) -> Result<(), XFetchError> {
    remove_addon(kind, name)?;
    if json {
        return output::print_json(&serde_json::json!({
            "schema_version": output::JSON_SCHEMA_VERSION,
            "status": "removed",
            "kind": kind.label(),
            "name": name,
        }));
    }
    runtime::info(format!("Removed {} '{}'", kind.label(), name));
    Ok(())
}

fn list_installed(kind: AddonKind) -> Result<Vec<(String, std::path::PathBuf)>, XFetchError> {
    match kind {
        AddonKind::Plugin => list_plugins(),
        AddonKind::Effect => list_effects(),
        AddonKind::Extension => list_extensions(),
        AddonKind::Command => crate::commands::list_commands(),
    }
    .map_err(XFetchError::Addon)
}

fn find_installed(kind: AddonKind, name: &str) -> Option<std::path::PathBuf> {
    kind.installed_path(name).or_else(|| match kind {
        AddonKind::Plugin => crate::plugins::find_plugin_binary(name),
        AddonKind::Effect => crate::effects::find_effect_binary(name),
        AddonKind::Extension => crate::extensions::find_extension_binary(name),
        AddonKind::Command => crate::commands::find_command_binary(name),
    })
}

fn remove_addon(kind: AddonKind, name: &str) -> Result<(), XFetchError> {
    match kind {
        AddonKind::Plugin => remove_plugin(name),
        AddonKind::Effect => remove_effect(name),
        AddonKind::Extension => remove_extension(name),
        AddonKind::Command => crate::commands::remove_command(name),
    }
    .map_err(XFetchError::Addon)
}
