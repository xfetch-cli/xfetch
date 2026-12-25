use crate::error::XFetchError;
use crate::runtime;
use std::fs;

use super::dirs::default_backup_dir;
use super::model::{BACKUP_PREFIX, SCHEMA_VERSION};
use super::store::collect_meta;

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

    let deleted: Vec<&super::model::BackupMeta> = backups.iter().skip(keep).collect();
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
