use crate::error::XFetchError;
use crate::runtime;
use std::path::PathBuf;

use super::bundle::create_bundle;
use super::model::{BACKUP_PREFIX, SAFETY_PREFIX, SCHEMA_VERSION};
use super::store::{read_passphrase, write_bundle};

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
