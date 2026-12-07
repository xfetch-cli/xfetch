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
        if kind == AddonKind::Layer {
            let mut value = serde_json::json!({
                "schema_version": output::JSON_SCHEMA_VERSION,
                "addon": output::AddonJson::from_entry(&entry),
            });
            match crate::layers::describe_layer(name) {
                Ok(description) => {
                    value["describe"] =
                        serde_json::to_value(description).unwrap_or(serde_json::Value::Null);
                }
                Err(err) => runtime::warn(format!("Could not describe layer '{name}': {err}")),
            }
            return output::print_json(&value);
        }
        print_addon_info_json(&entry)
    } else {
        addons::report::print_info(&entry);
        if kind == AddonKind::Layer {
            print_layer_description(name);
        }
        Ok(())
    }
}

fn print_layer_description(name: &str) {
    match crate::layers::describe_layer(name) {
        Ok(description) => {
            if !description.usage.is_empty() {
                println!();
                println!("Usage: {}", description.usage);
            }
            if !description.commands.is_empty() {
                println!();
                println!("Commands:");
                for command in &description.commands {
                    if command.description.is_empty() {
                        println!("  {}", command.name);
                    } else {
                        println!("  {}  {}", command.name, command.description);
                    }
                }
            }
            if !description.hooks.is_empty() {
                println!();
                println!("Hooks: {}", description.hooks.join(", "));
            }
        }
        Err(err) => runtime::warn(format!("Could not describe layer '{name}': {err}")),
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
        AddonKind::Layer => crate::layers::list_layers(),
    }
    .map_err(XFetchError::Addon)
}

fn find_installed(kind: AddonKind, name: &str) -> Option<std::path::PathBuf> {
    kind.installed_path(name).or_else(|| match kind {
        AddonKind::Plugin => crate::plugins::find_plugin_binary(name),
        AddonKind::Effect => crate::effects::find_effect_binary(name),
        AddonKind::Extension => crate::extensions::find_extension_binary(name),
        AddonKind::Command => crate::commands::find_command_binary(name),
        AddonKind::Layer => crate::layers::find_layer_binary(name),
    })
}

fn remove_addon(kind: AddonKind, name: &str) -> Result<(), XFetchError> {
    match kind {
        AddonKind::Plugin => remove_plugin(name),
        AddonKind::Effect => remove_effect(name),
        AddonKind::Extension => remove_extension(name),
        AddonKind::Command => crate::commands::remove_command(name),
        AddonKind::Layer => crate::layers::remove_layer(name),
    }
    .map_err(XFetchError::Addon)
}
