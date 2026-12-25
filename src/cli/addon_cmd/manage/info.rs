use crate::addons::model::{AddonEntry, AddonKind};
use crate::addons::{self};
use crate::cli::output;
use crate::cli::output::print_addon_info_json;
use crate::config::Config;
use crate::error::XFetchError;
use crate::runtime;

pub(crate) fn info(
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

fn find_installed(kind: AddonKind, name: &str) -> Option<std::path::PathBuf> {
    kind.installed_path(name).or_else(|| match kind {
        AddonKind::Plugin => crate::plugins::find_plugin_binary(name),
        AddonKind::Effect => crate::effects::find_effect_binary(name),
        AddonKind::Extension => crate::extensions::find_extension_binary(name),
        AddonKind::Command => crate::commands::find_command_binary(name),
        AddonKind::Layer => crate::layers::find_layer_binary(name),
    })
}
