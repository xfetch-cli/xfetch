use crate::config::{Config, default_config_path, parse_jsonc_str_strict};
use crate::error::XFetchError;
use std::fs;
use std::path::PathBuf;

use super::super::store::expand_path;

pub(crate) fn load_main_config(
    config_path: Option<String>,
) -> Result<(PathBuf, String), XFetchError> {
    let config_path = config_path
        .map(|value| expand_path(&value))
        .unwrap_or_else(default_config_path);

    if !config_path.is_file() {
        return Err(XFetchError::Config(format!(
            "no config file found at '{}'",
            config_path.display()
        )));
    }

    let main_content = fs::read_to_string(&config_path).map_err(|err| {
        XFetchError::Config(format!("cannot read '{}': {}", config_path.display(), err))
    })?;
    Ok((config_path, main_content))
}

pub(crate) fn parse_config_schema(
    main_content: &str,
    warnings: &mut Vec<String>,
) -> Option<Config> {
    match parse_jsonc_str_strict(main_content) {
        Ok(value) => match serde_json::from_value(value) {
            Ok(parsed) => Some(parsed),
            Err(err) => {
                warnings.push(format!("config schema could not be read: {err}"));
                None
            }
        },
        Err(err) => {
            warnings.push(format!("config could not be parsed: {err}"));
            None
        }
    }
}
