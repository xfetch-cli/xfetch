use serde_json::{Value, json};

pub(super) fn backup_schema() -> Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$id": "https://xfetch-cli.github.io/web/schemas/backup.json",
        "title": "xfetch backup",
        "type": "object",
        "properties": {
            "schema_version": { "type": "integer", "const": 1 },
            "created_unix": { "type": "integer" },
            "created_unix_ms": { "type": "integer" },
            "created_utc": { "type": "string" },
            "xfetch_version": { "type": "string" },
            "config_path": { "type": "string" },
            "theme": { "type": ["string", "null"] },
            "theme_path": { "type": ["string", "null"] },
            "config_providers": { "type": "array", "items": { "type": "string" } },
            "files": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "role": { "type": "string" },
                        "path": { "type": "string" },
                        "name": { "type": ["string", "null"] },
                        "encoding": { "type": ["string", "null"], "enum": ["base64", null] },
                        "content": { "type": "string" }
                    },
                    "required": ["role", "path", "content"]
                }
            },
            "missing": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "role": { "type": "string" },
                        "path": { "type": "string" },
                        "reason": { "type": "string" }
                    },
                    "required": ["role", "path", "reason"]
                }
            },
            "warnings": { "type": "array", "items": { "type": "string" } },
            "resolved_config": { "type": "object" }
        },
        "required": [
            "schema_version", "created_unix", "created_utc", "xfetch_version",
            "config_path", "config_providers", "files", "missing", "warnings",
            "resolved_config"
        ]
    })
}
