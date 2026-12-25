use crate::error::XFetchError;
use crate::runtime;

use super::prompt::confirm;
use super::remove::{backup_path, purge_dirs, remove_binary};

pub fn run(purge: bool, yes: bool, json: bool) -> Result<(), XFetchError> {
    if !confirm(purge, yes)? {
        return Ok(());
    }

    let current = std::env::current_exe()
        .map_err(|err| XFetchError::Fatal(format!("cannot locate the xfetch binary: {err}")))?;
    let mut removed = Vec::new();

    if purge {
        for dir in purge_dirs() {
            if dir.exists() {
                std::fs::remove_dir_all(&dir).map_err(|err| {
                    XFetchError::Fatal(format!("cannot remove '{}': {}", dir.display(), err))
                })?;
                removed.push(dir.display().to_string());
            }
        }
    }

    let backup = backup_path(&current);
    if backup.is_file() {
        let _ = std::fs::remove_file(&backup);
    }
    remove_binary(&current)?;
    removed.push(current.display().to_string());

    if json {
        return crate::cli::output::print_json(&serde_json::json!({
            "schema_version": crate::cli::output::JSON_SCHEMA_VERSION,
            "status": "uninstalled",
            "purged": purge,
            "removed": removed,
        }));
    }
    runtime::info("xfetch uninstalled.");
    for path in &removed {
        println!("  {path}");
    }
    Ok(())
}
