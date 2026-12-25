use serde_json::{Value, json};

pub(super) fn addon_schema() -> Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$id": "https://xfetch-cli.github.io/web/schemas/addon.json",
        "title": "xfetch addon output",
        "type": "object",
        "properties": {
            "schema_version": { "type": "integer", "const": 1 },
            "kind": { "type": "string", "enum": ["plugin", "effect", "extension", "command", "layer"] },
            "name": { "type": "string" },
            "path": { "type": "string" },
            "runtime": { "type": "string" },
            "manifest_kind": { "type": "string" },
            "version": { "type": ["string", "null"] },
            "description": { "type": ["string", "null"] },
            "enabled": { "type": "boolean" },
            "capabilities": { "type": "array", "items": { "type": "string" } },
            "limits": { "type": ["string", "null"] },
            "config": { "type": "array", "items": { "type": "string" } },
            "manifest_source": { "type": ["string", "null"] },
            "installed_source": { "type": ["string", "null"] },
            "addons": { "type": "array", "items": { "type": "object" } },
            "checks": { "type": "array", "items": { "type": "object" } }
        },
        "required": ["schema_version"]
    })
}
