use serde_json::{Value, json};

use super::common::base;

pub(super) fn config_schema() -> Value {
    let _ = base("config");
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$id": "https://xfetch-cli.github.io/web/schemas/config.json",
        "title": "xfetch resolved config",
        "type": "object",
        "additionalProperties": true
    })
}
