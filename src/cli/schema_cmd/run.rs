use crate::cli::args::SchemaKind;
use crate::cli::output;
use crate::error::XFetchError;
use serde_json::json;

use super::addon::addon_schema;
use super::backup::backup_schema;
use super::config::config_schema;
use super::doctor::doctor_schema;
use super::fetch::fetch_schema;
use super::update::update_schema;

pub fn run(kind: SchemaKind) -> Result<(), XFetchError> {
    let value = match kind {
        SchemaKind::Fetch => fetch_schema(),
        SchemaKind::Backup => backup_schema(),
        SchemaKind::Addon => addon_schema(),
        SchemaKind::Update => update_schema(),
        SchemaKind::Doctor => doctor_schema(),
        SchemaKind::Config => config_schema(),
        SchemaKind::All => json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "title": "xfetch CLI outputs",
            "type": "object",
            "properties": {
                "fetch": fetch_schema(),
                "backup": backup_schema(),
                "addon": addon_schema(),
                "update": update_schema(),
                "doctor": doctor_schema(),
                "config": config_schema(),
            },
        }),
    };
    output::print_json(&value)
}
