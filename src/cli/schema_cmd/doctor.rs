use serde_json::{Value, json};

pub(super) fn doctor_schema() -> Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$id": "https://xfetch-cli.github.io/web/schemas/doctor.json",
        "title": "xfetch doctor output",
        "type": "object",
        "properties": {
            "schema_version": { "type": "integer", "const": 1 },
            "version": { "type": "string" },
            "platform": {
                "type": "object",
                "properties": {
                    "os": { "type": "string" },
                    "arch": { "type": "string" },
                    "family": { "type": "string" },
                    "details": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "name": { "type": "string" },
                                "value": { "type": "string" }
                            },
                            "required": ["name", "value"]
                        }
                    }
                },
                "required": ["os", "arch", "family", "details"]
            },
            "checks": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "category": { "type": "string" },
                        "name": { "type": "string" },
                        "status": { "type": "string", "enum": ["ok", "warn", "fail"] },
                        "detail": { "type": "string" }
                    },
                    "required": ["category", "name", "status", "detail"]
                }
            },
            "fixes": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "action": { "type": "string" },
                        "detail": { "type": "string" }
                    },
                    "required": ["action", "detail"]
                }
            }
        },
        "required": ["schema_version", "version", "platform", "checks", "fixes"]
    })
}
