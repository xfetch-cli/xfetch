use crate::cli::args::Cli;
use crate::cli::output::print_json;
use crate::config::{Config, parse_jsonc_file_strict, parse_jsonc_str_strict, resolve_theme_path};
use crate::error::XFetchError;
use crate::runtime;
use std::fs;
use std::path::Path;

pub(super) fn validate(path: &Path, cli: &Cli, explicit: bool) -> Result<(), XFetchError> {
    if !path.exists() {
        if explicit {
            return Err(XFetchError::Config(format!(
                "config file '{}' does not exist",
                path.display()
            )));
        }
        if cli.json {
            return print_json(&serde_json::json!({
                "schema_version": 1,
                "valid": true,
                "path": path.display().to_string(),
                "exists": false,
            }));
        }
        runtime::info(format!(
            "Config not found at {}; defaults will be used.",
            path.display()
        ));
        return Ok(());
    }

    let value = parse_jsonc_file_strict(path).map_err(XFetchError::Config)?;
    let config: Config = serde_json::from_value(value)
        .map_err(|err| XFetchError::Config(format!("invalid config schema: {err}")))?;

    if let Some(theme) = &config.theme
        && resolve_theme_path(theme).is_none()
    {
        return Err(XFetchError::Config(format!(
            "theme '{}' referenced by the config was not found",
            theme
        )));
    }

    if cli.json {
        return print_json(&serde_json::json!({
            "schema_version": 1,
            "valid": true,
            "path": path.display().to_string(),
            "exists": true,
        }));
    }
    println!("Config OK: {}", path.display());
    Ok(())
}

pub(super) fn validate_config_file(path: &Path) -> Result<(), XFetchError> {
    let content = fs::read_to_string(path)
        .map_err(|err| XFetchError::Config(format!("cannot read '{}': {}", path.display(), err)))?;
    let value = parse_jsonc_str_strict(&content).map_err(XFetchError::Config)?;
    serde_json::from_value::<Config>(value)
        .map(|_| ())
        .map_err(|err| XFetchError::Config(format!("invalid config schema: {err}")))
}
