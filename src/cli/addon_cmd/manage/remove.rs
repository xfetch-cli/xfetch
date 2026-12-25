use crate::addons::model::AddonKind;
use crate::cli::output;
use crate::effects::remove_effect;
use crate::error::XFetchError;
use crate::extensions::remove_extension;
use crate::plugins::remove_plugin;
use crate::runtime;

pub(crate) fn remove(kind: AddonKind, name: &str, json: bool) -> Result<(), XFetchError> {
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
