use super::super::text::remove_top_level_key;
use super::remove::remove_path;
use crate::cli::args::Cli;
use crate::cli::output::print_json;
use crate::config::{Config, parse_jsonc_str_strict};
use crate::error::XFetchError;
use crate::runtime;
use std::fs;
use std::path::Path;

pub(crate) fn unset_value(path: &Path, key: &str, cli: &Cli) -> Result<(), XFetchError> {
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
