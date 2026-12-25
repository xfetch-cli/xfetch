use crate::error::XFetchError;
use console::strip_ansi_codes;
use serde::Serialize;
use std::collections::BTreeMap;

use super::JSON_SCHEMA_VERSION;

#[derive(Debug, Serialize)]
pub struct GetJson {
    pub schema_version: u32,
    pub values: BTreeMap<String, Option<String>>,
}

pub fn print_json<T: Serialize>(value: &T) -> Result<(), XFetchError> {
    let text = serde_json::to_string_pretty(value)
        .map_err(|err| XFetchError::Fatal(format!("failed to serialize JSON: {}", err)))?;
    println!("{text}");
    Ok(())
}

pub fn print_values(
    values: &BTreeMap<String, Option<String>>,
    keys: &[String],
    json: bool,
) -> Result<(), XFetchError> {
    if json {
        let values = values
            .iter()
            .map(|(key, value)| {
                (
                    key.clone(),
                    value
                        .as_ref()
                        .map(|text| strip_ansi_codes(text).to_string()),
                )
            })
            .collect();
        return print_json(&GetJson {
            schema_version: JSON_SCHEMA_VERSION,
            values,
        });
    }

    if keys.len() == 1 {
        if let Some(Some(value)) = values.iter().next().map(|(_, value)| value) {
            println!("{value}");
        }
        return Ok(());
    }

    for key in keys {
        let value = values
            .get(key)
            .and_then(|value| value.as_deref())
            .unwrap_or("");
        let single_line = value.replace('\n', "\\n");
        println!("{key}={single_line}");
    }
    Ok(())
}
