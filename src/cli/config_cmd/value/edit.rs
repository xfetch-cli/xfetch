use super::super::text::set_top_level_string;
use super::set::set_path;
use crate::cli::args::Cli;
use crate::cli::output::print_json;
use crate::config::{Config, parse_jsonc_str_strict};
use crate::error::XFetchError;
use crate::runtime;
use serde_json::Value;
use std::fs;
use std::path::Path;

pub(crate) fn set_value(path: &Path, key: &str, value: &str, cli: &Cli) -> Result<(), XFetchError> {
    let content = if path.exists() {
        fs::read_to_string(path).map_err(|err| {
            XFetchError::Config(format!("cannot read '{}': {}", path.display(), err))
        })?
    } else {
        "{\n}\n".to_string()
    };

    let parsed_value =
        serde_json::from_str::<Value>(value).unwrap_or_else(|_| Value::String(value.to_string()));
    let new_json = serde_json::to_string(&parsed_value)
        .map_err(|err| XFetchError::Config(format!("failed to serialize the value: {err}")))?;
    let segments = crate::cli::jsonc_edit::parse_path(key);

    let updated = if let Some(updated) =
        crate::cli::jsonc_edit::replace_value_preserving(&content, &segments, &new_json)
    {
        updated
    } else if !key.contains('.')
        && let Value::String(text) = &parsed_value
        && let Some(updated) = set_top_level_string(&content, key, text)
    {
        updated
    } else {
        let mut root = parse_jsonc_str_strict(&content).map_err(XFetchError::Config)?;
        set_path(&mut root, key, parsed_value)?;
        serde_json::to_string_pretty(&root)
            .map_err(|err| XFetchError::Config(format!("failed to serialize config: {err}")))?
    };

    let updated_value = parse_jsonc_str_strict(&updated).map_err(XFetchError::Config)?;
    serde_json::from_value::<Config>(updated_value).map_err(|err| {
        XFetchError::Config(format!(
            "the new value would make the config invalid: {err}"
        ))
    })?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| {
            XFetchError::Config(format!("cannot create '{}': {}", parent.display(), err))
        })?;
    }
    crate::atomic_fs::write_atomic(path, updated.as_bytes()).map_err(|err| {
        XFetchError::Config(format!("cannot write '{}': {}", path.display(), err))
    })?;

    if cli.json {
        return print_json(&serde_json::json!({
            "schema_version": 1,
            "path": path.display().to_string(),
            "key": key,
            "value": value,
        }));
    }
    runtime::info(format!("Set {} = {}", key, value));
    Ok(())
}
