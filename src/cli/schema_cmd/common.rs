use serde_json::{Value, json};

pub(super) fn base(title: &str) -> Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$id": format!("https://xfetch-cli.github.io/web/schemas/{}.json", title.to_ascii_lowercase()),
        "title": format!("xfetch {}", title),
        "type": "object",
        "properties": {
            "schema_version": { "type": "integer", "const": 1 }
        },
        "required": ["schema_version"]
    })
}
