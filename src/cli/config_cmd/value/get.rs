use crate::cli::args::Cli;
use crate::cli::output::print_json;
use crate::config::{ConfigOverrides, load_config_with_overrides};
use crate::error::XFetchError;
use serde_json::Value;
use std::path::Path;

pub(crate) fn get_value(
    path: &Path,
    key: &str,
    cli: &Cli,
    overrides: &ConfigOverrides,
    config_path: Option<String>,
) -> Result<(), XFetchError> {
    let config = load_config_with_overrides(config_path, overrides);
    let value = serde_json::to_value(&config)
        .map_err(|err| XFetchError::Config(format!("failed to serialize config: {err}")))?;
    let found = super::super::text::lookup(&value, key).ok_or_else(|| {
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
