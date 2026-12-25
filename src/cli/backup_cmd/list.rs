use crate::error::XFetchError;

use super::dirs::default_backup_dir;
use super::model::SCHEMA_VERSION;
use super::store::{collect_meta, format_size};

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
