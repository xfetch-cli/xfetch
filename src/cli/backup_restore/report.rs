use crate::cli::backup_cmd::{MissingFile, SCHEMA_VERSION};
use crate::error::XFetchError;
use crate::runtime;
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub(super) fn emit_report(
    json: bool,
    backup_path: &Path,
    dry_run: bool,
    root: Option<&str>,
    restored: &[String],
    missing: &[MissingFile],
    safety: Option<&Path>,
    validation: Option<&serde_json::Value>,
) -> Result<(), XFetchError> {
    if json {
        return crate::cli::output::print_json(&serde_json::json!({
            "schema_version": SCHEMA_VERSION,
            "backup": backup_path.display().to_string(),
            "dry_run": dry_run,
            "root": root,
            "restored": restored,
            "missing": missing,
            "safety_backup": safety.map(|path| path.display().to_string()),
            "validation": validation,
        }));
    }

    if dry_run {
        runtime::info(format!(
            "Would restore {} files from {}",
            restored.len(),
            backup_path.display()
        ));
    } else {
        runtime::info(format!(
            "Restored {} files from {}",
            restored.len(),
            backup_path.display()
        ));
    }
    for path in restored {
        println!("  {path}");
    }
    if let Some(safety) = safety {
        runtime::info(format!("Safety backup: {}", safety.display()));
    }
    if let Some(validation) = validation
        && !validation["valid"].as_bool().unwrap_or(true)
    {
        runtime::info(format!(
            "Warning: the restored config is invalid: {}",
            validation["error"].as_str().unwrap_or("unknown error")
        ));
    }
    Ok(())
}
