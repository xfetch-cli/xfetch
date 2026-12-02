use super::super::super::{BackupFile, MissingFile};
use super::files::{add_asset_file, add_file_text};
use crate::cli::backup_cmd::store::expand_path;
use crate::config::{Config, resolve_theme_path};
use std::collections::HashSet;
use std::fs;

pub(crate) fn collect_theme(
    config: &Config,
    files: &mut Vec<BackupFile>,
    missing: &mut Vec<MissingFile>,
    seen: &mut HashSet<String>,
) {
    let Some(theme) = &config.theme else {
        return;
    };
    if let Some(path) = resolve_theme_path(theme) {
        match fs::read_to_string(&path) {
            Ok(content) => add_file_text(files, seen, "theme", &path, Some(theme), &content),
            Err(err) => missing.push(MissingFile {
                role: "theme".to_string(),
                path: path.display().to_string(),
                reason: err.to_string(),
            }),
        }
    } else {
        missing.push(MissingFile {
            role: "theme".to_string(),
            path: theme.clone(),
            reason: "theme not found".to_string(),
        });
    }
}

pub(crate) fn collect_config_asset(
    config: &Config,
    files: &mut Vec<BackupFile>,
    missing: &mut Vec<MissingFile>,
    warnings: &mut Vec<String>,
    seen: &mut HashSet<String>,
) {
    let (value, role) = if let Some(path) = &config.logo_path {
        (Some(path.as_str()), "logo")
    } else if let Some(path) = &config.ascii {
        (Some(path.as_str()), "ascii")
    } else {
        (None, "asset")
    };
    let Some(value) = value else {
        return;
    };
    let path = expand_path(value);
    if path.is_file() {
        add_asset_file(files, missing, warnings, seen, role, &path, None);
    } else {
        missing.push(MissingFile {
            role: role.to_string(),
            path: path.display().to_string(),
            reason: "file not found".to_string(),
        });
    }
}
