use super::store::{format_utc, now_unix, now_unix_ms};
use super::*;
use crate::config::{
    Config, ConfigOverrides, default_config_path, load_config_with_overrides, resolve_theme_path,
};
use std::collections::HashSet;
use std::fs;

mod collect;
use collect::*;

pub(super) fn create_bundle(
    config_path: Option<String>,
    with_addons: bool,
) -> Result<BackupBundle, XFetchError> {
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

    let mut files = Vec::new();
    let mut missing = Vec::new();
    let mut warnings = Vec::new();
    let mut seen = HashSet::new();

    add_file_text(
        &mut files,
        &mut seen,
        "config",
        &config_path,
        None,
        &main_content,
    );

    let mut config: Option<Config> = None;
    match parse_jsonc_str_strict(&main_content) {
        Ok(value) => match serde_json::from_value(value) {
            Ok(parsed) => config = Some(parsed),
            Err(err) => warnings.push(format!("config schema could not be read: {err}")),
        },
        Err(err) => warnings.push(format!("config could not be parsed: {err}")),
    }

    let theme_path = config
        .as_ref()
        .and_then(|config| config.theme.as_ref())
        .and_then(|theme| resolve_theme_path(theme))
        .map(|path| path.display().to_string());

    let mut providers = Vec::new();
    if let Some(config) = &config {
        collect_config_references(
            config,
            &config_path,
            &mut files,
            &mut missing,
            &mut warnings,
            &mut seen,
            &mut providers,
            0,
        );
    }

    if with_addons {
        collect_addons(&mut files, &mut missing, &mut warnings, &mut seen);
    }

    let resolved = load_config_with_overrides(
        Some(config_path.to_string_lossy().into_owned()),
        &ConfigOverrides::default(),
    );
    let resolved_config = serde_json::to_value(&resolved).unwrap_or_else(|_| serde_json::json!({}));
    let created_unix = now_unix();
    let created_unix_ms = now_unix_ms();

    Ok(BackupBundle {
        schema_version: SCHEMA_VERSION,
        created_unix,
        created_unix_ms,
        created_utc: format_utc(created_unix),
        xfetch_version: env!("CARGO_PKG_VERSION").to_string(),
        config_path: config_path.display().to_string(),
        theme: config.as_ref().and_then(|config| config.theme.clone()),
        theme_path,
        config_providers: providers,
        files,
        missing,
        warnings,
        resolved_config,
    })
}
