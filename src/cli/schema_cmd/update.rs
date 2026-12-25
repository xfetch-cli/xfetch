use serde_json::{Value, json};

pub(super) fn update_schema() -> Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$id": "https://xfetch-cli.github.io/web/schemas/update.json",
        "title": "xfetch update check output",
        "type": "object",
        "properties": {
            "schema_version": { "type": "integer", "const": 1 },
            "status": {
                "type": "string",
                "enum": ["up-to-date", "update-available", "updated", "manual", "rolled-back"]
            },
            "current": { "type": "string" },
            "latest": { "type": "string" },
            "method": { "type": "string" },
            "command": { "type": "string" },
            "path": { "type": "string" },
            "message": { "type": "string" },
            "update_available": { "type": "boolean" }
        },
        "required": ["schema_version", "status"]
    })
}
