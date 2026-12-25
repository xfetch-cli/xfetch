use crate::config::{Config, parse_jsonc_str_strict};
use std::fs;
use std::path::Path;

pub(crate) fn validate_restored_config(path: &Path) -> serde_json::Value {
    match fs::read_to_string(path) {
        Ok(content) => match parse_jsonc_str_strict(&content) {
            Ok(value) => match serde_json::from_value::<Config>(value) {
                Ok(_) => serde_json::json!({"valid": true}),
                Err(err) => serde_json::json!({"valid": false, "error": err.to_string()}),
            },
            Err(err) => serde_json::json!({"valid": false, "error": err}),
        },
        Err(err) => serde_json::json!({"valid": false, "error": err.to_string()}),
    }
}
