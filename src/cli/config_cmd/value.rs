use super::text::{remove_top_level_key, set_top_level_string};
use crate::cli::args::Cli;
use crate::cli::output::print_json;
use crate::config::{Config, ConfigOverrides, load_config_with_overrides, parse_jsonc_str_strict};
use crate::error::XFetchError;
use crate::runtime;
use serde_json::Value;
use std::fs;
use std::path::Path;

pub(super) fn get_value(
    path: &Path,
    key: &str,
    cli: &Cli,
    overrides: &ConfigOverrides,
    config_path: Option<String>,
) -> Result<(), XFetchError> {
    let config = load_config_with_overrides(config_path, overrides);
    let value = serde_json::to_value(&config)
        .map_err(|err| XFetchError::Config(format!("failed to serialize config: {err}")))?;
    let found = super::text::lookup(&value, key).ok_or_else(|| {
        XFetchError::NotFound(format!(
            "config key '{}' was not found in {}",
            key,
            path.display()
        ))
    })?;

    if cli.json {
        return print_json(found);
    }
    match found {
        Value::String(text) => println!("{text}"),
        other => {
            let text = serde_json::to_string_pretty(other).unwrap_or_default();
            println!("{text}");
        }
    }
    Ok(())
}

pub(super) fn set_value(path: &Path, key: &str, value: &str, cli: &Cli) -> Result<(), XFetchError> {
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

pub(super) fn unset_value(path: &Path, key: &str, cli: &Cli) -> Result<(), XFetchError> {
    let content = fs::read_to_string(path)
        .map_err(|err| XFetchError::Config(format!("cannot read '{}': {}", path.display(), err)))?;
    let segments = crate::cli::jsonc_edit::parse_path(key);

    let line_removed = remove_top_level_key(&content, key);
    let updated = if let Some(updated) = line_removed
        && parse_jsonc_str_strict(&updated).is_ok()
    {
        updated
    } else {
        let mut root = parse_jsonc_str_strict(&content).map_err(XFetchError::Config)?;
        remove_path(&mut root, &segments)?;
        serde_json::to_string_pretty(&root)
            .map_err(|err| XFetchError::Config(format!("failed to serialize config: {err}")))?
    };

    let updated_value = parse_jsonc_str_strict(&updated).map_err(XFetchError::Config)?;
    serde_json::from_value::<Config>(updated_value).map_err(|err| {
        XFetchError::Config(format!(
            "removing the value would make the config invalid: {err}"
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
            "status": "unset",
        }));
    }
    runtime::info(format!("Unset {key}"));
    Ok(())
}

fn remove_path(
    root: &mut Value,
    segments: &[crate::cli::jsonc_edit::Segment],
) -> Result<(), XFetchError> {
    use crate::cli::jsonc_edit::Segment;
    if segments.is_empty() {
        return Err(XFetchError::Usage("empty config key".to_string()));
    }

    let mut current = root;
    for segment in &segments[..segments.len() - 1] {
        current = match (current, segment) {
            (Value::Object(map), Segment::Key(key)) => map.get_mut(key).ok_or_else(|| {
                XFetchError::NotFound(format!("config key '{}' was not found", key))
            })?,
            (Value::Array(items), Segment::Index(index)) => {
                items.get_mut(*index).ok_or_else(|| {
                    XFetchError::NotFound(format!("array index {index} was not found"))
                })?
            }
            _ => {
                return Err(XFetchError::NotFound(
                    "config path was not found".to_string(),
                ));
            }
        };
    }

    match (current, segments.last().expect("checked above")) {
        (Value::Object(map), Segment::Key(key)) => map
            .remove(key)
            .map(|_| ())
            .ok_or_else(|| XFetchError::NotFound(format!("config key '{}' was not found", key))),
        (Value::Array(items), Segment::Index(index)) => {
            if *index < items.len() {
                items.remove(*index);
                Ok(())
            } else {
                Err(XFetchError::NotFound(format!(
                    "array index {index} was not found"
                )))
            }
        }
        _ => Err(XFetchError::NotFound(
            "config path was not found".to_string(),
        )),
    }
}

fn set_path(root: &mut Value, key: &str, value: Value) -> Result<(), XFetchError> {
    let segments = crate::cli::jsonc_edit::parse_path(key);
    if segments.is_empty() {
        return Err(XFetchError::Usage("empty config key".to_string()));
    }
    set_path_segments(root, &segments, value)
}

fn set_path_segments(
    current: &mut Value,
    segments: &[crate::cli::jsonc_edit::Segment],
    value: Value,
) -> Result<(), XFetchError> {
    use crate::cli::jsonc_edit::Segment;
    if segments.is_empty() {
        *current = value;
        return Ok(());
    }

    match &segments[0] {
        Segment::Key(name) => {
            if !current.is_object() {
                *current = Value::Object(serde_json::Map::new());
            }
            let object = current.as_object_mut().expect("object just ensured");
            let entry = object.entry(name.clone()).or_insert(Value::Null);
            set_path_segments(entry, &segments[1..], value)
        }
        Segment::Index(index) => {
            if !current.is_array() {
                *current = Value::Array(Vec::new());
            }
            let items = current.as_array_mut().expect("array just ensured");
            if *index > items.len() {
                return Err(XFetchError::Usage(format!(
                    "array index {index} is out of range (length {})",
                    items.len()
                )));
            }
            if *index == items.len() {
                items.push(Value::Null);
            }
            set_path_segments(&mut items[*index], &segments[1..], value)
        }
    }
}
