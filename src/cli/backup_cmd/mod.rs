mod bundle;
mod store;

use crate::config::{Config, config_dir, parse_jsonc_str_strict};
use crate::error::XFetchError;
use crate::runtime;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use bundle::*;
use store::*;

pub(super) use store::{
    expand_path, latest_backup, latest_in_dir, load_bundle, read_optional_passphrase,
};

pub(super) const SCHEMA_VERSION: u32 = 1;
const BACKUP_PREFIX: &str = "xfetch-backup-";
const SAFETY_PREFIX: &str = "pre-restore-";
pub(super) const MAX_ASSET_BYTES: u64 = 8 * 1024 * 1024;
pub(super) const MAX_ADDON_BYTES: u64 = 64 * 1024 * 1024;
const MAX_TOTAL_ADDON_BYTES: u64 = 512 * 1024 * 1024;
/// Hard cap for a backup file and for its decompressed JSON.
const MAX_RESTORE_BUNDLE_BYTES: u64 = 1024 * 1024 * 1024;
/// Hard cap for the number of entries in one bundle.
const MAX_RESTORE_FILES: usize = 20_000;
const ENCRYPTION_MAGIC: &[u8] = b"XFBACKUP1";

#[derive(Debug, Serialize, Deserialize)]
pub struct BackupBundle {
    pub schema_version: u32,
    pub created_unix: u64,
    #[serde(default)]
    pub created_unix_ms: u64,
    pub created_utc: String,
    pub xfetch_version: String,
    pub config_path: String,
    pub theme: Option<String>,
    pub theme_path: Option<String>,
    pub config_providers: Vec<String>,
    pub files: Vec<BackupFile>,
    pub missing: Vec<MissingFile>,
    pub warnings: Vec<String>,
    pub resolved_config: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BackupFile {
    pub role: String,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encoding: Option<String>,
    pub content: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MissingFile {
    pub role: String,
    pub path: String,
    pub reason: String,
}

#[derive(Debug, Deserialize)]
struct Route {
    #[serde(rename = "_name", default)]
    name: Option<String>,
    path: String,
}

#[derive(Debug)]
struct BackupMeta {
    path: PathBuf,
    created_unix: u64,
    created_unix_ms: u64,
    created_utc: String,
    files: usize,
    missing: usize,
    size: u64,
    compressed: bool,
}

pub fn default_backup_dir() -> PathBuf {
    config_dir().join("xfetch").join("backups")
}

pub fn backup(
    config_path: Option<String>,
    output: Option<String>,
    with_addons: bool,
    compress: bool,
    encrypt: bool,
    passphrase_file: Option<String>,
    json: bool,
) -> Result<(), XFetchError> {
    let bundle = create_bundle(config_path, with_addons)?;
    let passphrase = if encrypt {
        Some(read_passphrase(passphrase_file.as_deref())?)
    } else {
        None
    };
    let path = write_bundle(
        &bundle,
        output.as_deref(),
        BACKUP_PREFIX,
        compress,
        encrypt,
        passphrase.as_deref(),
    )?;

    if json {
        return crate::cli::output::print_json(&serde_json::json!({
            "schema_version": SCHEMA_VERSION,
            "path": path.display().to_string(),
            "files": bundle.files.len(),
            "missing": bundle.missing.len(),
            "warnings": bundle.warnings,
            "with_addons": with_addons,
            "compressed": compress,
            "encrypted": encrypt,
        }));
    }

    runtime::info(format!("Backup written to {}", path.display()));
    runtime::info(format!(
        "Files: {} backed up, {} missing.",
        bundle.files.len(),
        bundle.missing.len()
    ));
    Ok(())
}

pub fn safety_backup(config_path: Option<String>) -> Result<Option<PathBuf>, XFetchError> {
    match create_bundle(config_path, false) {
        Ok(bundle) => match write_bundle(&bundle, None, SAFETY_PREFIX, false, false, None) {
            Ok(path) => Ok(Some(path)),
            Err(err) => {
                runtime::info(format!("Warning: could not write the safety backup: {err}"));
                Ok(None)
            }
        },
        Err(err) => {
            runtime::info(format!(
                "Warning: could not back up the current config: {err}"
            ));
            Ok(None)
        }
    }
}

pub fn list_backups(json: bool) -> Result<(), XFetchError> {
    let mut backups = collect_meta(&default_backup_dir())?;
    backups.sort_by_key(|meta| std::cmp::Reverse((meta.created_unix_ms, meta.created_unix)));

    if json {
        let entries: Vec<serde_json::Value> = backups
            .iter()
            .map(|meta| {
                serde_json::json!({
                    "path": meta.path.display().to_string(),
                    "created_unix": meta.created_unix,
                    "created_utc": meta.created_utc,
                    "files": meta.files,
                    "missing": meta.missing,
                    "size": meta.size,
                    "compressed": meta.compressed,
                })
            })
            .collect();
        return crate::cli::output::print_json(&serde_json::json!({
            "schema_version": SCHEMA_VERSION,
            "backups": entries,
        }));
    }

    if backups.is_empty() {
        println!("No backups found.");
        return Ok(());
    }
    println!(
        "{:<20} {:<8} {:<8} {:<10} PATH",
        "CREATED", "FILES", "MISSING", "SIZE"
    );
    for meta in &backups {
        println!(
            "{:<20} {:<8} {:<8} {:<10} {}",
            meta.created_utc,
            meta.files,
            meta.missing,
            format_size(meta.size),
            meta.path.display()
        );
    }
    Ok(())
}

pub fn prune(keep: usize, dry_run: bool, json: bool) -> Result<(), XFetchError> {
    let dir = default_backup_dir();
    let mut backups = collect_meta(&dir)?;
    backups.retain(|meta| {
        meta.path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with(BACKUP_PREFIX))
    });
    backups.sort_by_key(|meta| std::cmp::Reverse((meta.created_unix_ms, meta.created_unix)));

    let deleted: Vec<&BackupMeta> = backups.iter().skip(keep).collect();
    if !dry_run {
        for meta in &deleted {
            fs::remove_file(&meta.path).map_err(|err| {
                XFetchError::Config(format!("cannot delete '{}': {}", meta.path.display(), err))
            })?;
        }
    }

    if json {
        return crate::cli::output::print_json(&serde_json::json!({
            "schema_version": SCHEMA_VERSION,
            "kept": backups.len().saturating_sub(deleted.len()),
            "deleted": deleted
                .iter()
                .map(|meta| meta.path.display().to_string())
                .collect::<Vec<_>>(),
            "dry_run": dry_run,
        }));
    }

    if deleted.is_empty() {
        runtime::info("No backups to prune.");
    } else if dry_run {
        runtime::info(format!("Would delete {} old backups.", deleted.len()));
        for meta in &deleted {
            println!("  {}", meta.path.display());
        }
    } else {
        runtime::info(format!("Deleted {} old backups.", deleted.len()));
        for meta in &deleted {
            println!("  {}", meta.path.display());
        }
    }
    Ok(())
}

pub(super) fn validate_restored_config(path: &Path) -> serde_json::Value {
    match fs::read_to_string(path) {
        Ok(content) => match parse_jsonc_str_strict(&content) {
            Ok(value) => match serde_json::from_value::<Config>(value) {
                Ok(_) => serde_json::json!({"valid": true}),
                Err(err) => serde_json::json!({"valid": false, "error": err.to_string()}),
            },
            Err(err) => serde_json::json!({"valid": false, "error": err}),
        },
        Err(err) => serde_json::json!({"valid": false, "error": err.to_string()}),
    }
}

#[cfg(test)]
mod tests {
    use super::store::{expand_path, format_utc};
    use super::*;
    use base64::Engine;
    use base64::engine::general_purpose::STANDARD as BASE64;

    #[test]
    fn format_utc_matches_a_known_timestamp() {
        assert_eq!(format_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_utc(1_600_000_000), "2020-09-13T12:26:40Z");
    }

    #[test]
    fn expand_path_handles_home_and_relative_paths() {
        assert!(expand_path("~/x").is_absolute());
        assert_eq!(expand_path("relative"), PathBuf::from("relative"));
    }

    #[test]
    fn text_and_binary_files_roundtrip_through_base64() {
        let original = b"\x00\x01hello";
        let encoded = BASE64.encode(original);
        assert_eq!(BASE64.decode(encoded).unwrap(), original);
    }
}
