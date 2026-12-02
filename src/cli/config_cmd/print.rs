use crate::cli::args::Cli;
use crate::cli::output::print_json;
use crate::config::{ConfigOverrides, load_config_with_overrides};
use crate::error::XFetchError;
use std::fs;
use std::path::Path;

pub(super) fn print_config(
    path: &Path,
    raw: bool,
    cli: &Cli,
    overrides: &ConfigOverrides,
    config_path: Option<String>,
) -> Result<(), XFetchError> {
    if raw {
        let content = fs::read_to_string(path).map_err(|err| {
            XFetchError::Config(format!("cannot read '{}': {}", path.display(), err))
        })?;
        print!("{content}");
        if !content.ends_with('\n') {
            println!();
        }
        return Ok(());
    }

    let config = load_config_with_overrides(config_path, overrides);
    let value = serde_json::to_value(&config)
        .map_err(|err| XFetchError::Config(format!("failed to serialize config: {err}")))?;
    if cli.json {
        return print_json(&value);
    }
    let text = serde_json::to_string_pretty(&value)
        .map_err(|err| XFetchError::Config(format!("failed to serialize config: {err}")))?;
    println!("{text}");
    Ok(())
}
