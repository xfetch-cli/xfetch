use crate::addons;
use crate::addons::model::AddonKind;
use crate::cli::output::{self, print_json};
use crate::error::{self, XFetchError};
use crate::runtime;

pub(super) fn rollback(kind: AddonKind, name: &str, json: bool) -> Result<(), XFetchError> {
    addons::update::rollback(kind, name).map_err(XFetchError::Addon)?;
    if json {
        return output::print_json(&serde_json::json!({
            "schema_version": output::JSON_SCHEMA_VERSION,
            "status": "rolled-back",
            "kind": kind.label(),
            "name": name,
        }));
    }
    runtime::info(format!("Rolled back {} '{}'.", kind.label(), name));
    Ok(())
}

pub(super) fn update_addon(
    kind: AddonKind,
    name: Option<String>,
    options: addons::update::UpdateOptions,
    json: bool,
) -> Result<(), XFetchError> {
    if json && !options.check {
        return Err(XFetchError::Usage(
            "--json for addon updates requires --check.".to_string(),
        ));
    }
    if runtime::offline() {
        return Err(XFetchError::Network(
            "network access is disabled by --offline".to_string(),
        ));
    }

    if json {
        let checks = addons::update::check(
            kind,
            name.as_deref(),
            options.all,
            options.source,
            options.prebuilt,
        )
        .map_err(XFetchError::Network)?;
        return print_json(&serde_json::json!({
            "schema_version": output::JSON_SCHEMA_VERSION,
            "kind": kind.label(),
            "checks": checks,
        }));
    }

    let check = options.check;
    let available =
        addons::update::run(kind, name.as_deref(), &options).map_err(XFetchError::Addon)?;
    if check && available {
        return Err(XFetchError::Exit(error::EXIT_GENERIC));
    }
    Ok(())
}
