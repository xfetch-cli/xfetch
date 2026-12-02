use super::backup_cmd::{
    SCHEMA_VERSION, expand_path, latest_backup, latest_in_dir, load_bundle,
    read_optional_passphrase, safety_backup, validate_restored_config,
};
use crate::error::XFetchError;
use crate::runtime;
use std::fs;

mod decode;
mod guard;
mod paths;
mod plan;

use decode::decode_restore_file;
use guard::prepare_restore_parent;
use paths::{absolute_restore_root, backup_original_root, normalize_lexical};
use plan::{PlannedRestore, estimated_restore_bytes, plan_restore_target, restore_file_limit};

const MAX_RESTORE_PAYLOAD_BYTES: u64 = 512 * 1024 * 1024;

pub fn restore(
    config_path: Option<String>,
    from: Option<String>,
    dry_run: bool,
    root: Option<String>,
    allow_external_paths: bool,
    passphrase_file: Option<String>,
    json: bool,
) -> Result<(), XFetchError> {
    if allow_external_paths && root.is_some() {
        return Err(XFetchError::Usage(
            "--allow-external-paths cannot be combined with --root".to_string(),
        ));
    }

    let backup_path = match from {
        Some(value) => {
            let path = expand_path(&value);
            if path.is_dir() {
                latest_in_dir(&path)?
            } else {
                path
            }
        }
        None => latest_backup()?,
    };
    let passphrase = read_optional_passphrase(passphrase_file.as_deref())?;
    let bundle = load_bundle(&backup_path, passphrase.as_deref())?;

    let remap_root = match root.as_deref() {
        Some(value) => Some(absolute_restore_root(value)?),
        None => None,
    };
    let config_override = config_path.as_deref().map(expand_path);
    let default_config = crate::config::default_config_path();
    let original_root = backup_original_root(&bundle.config_path);
    let allowed_root = normalize_lexical(&crate::config::config_dir().join("xfetch"))
        .unwrap_or_else(|| crate::config::config_dir().join("xfetch"));

    let mut plan = Vec::with_capacity(bundle.files.len());
    let mut payload_bytes = 0u64;
    for file in &bundle.files {
        let (target, confinement) = plan_restore_target(
            file,
            config_override.as_deref(),
            &default_config,
            remap_root.as_deref(),
            &original_root,
            &allowed_root,
            allow_external_paths,
        )?;
        let estimated = estimated_restore_bytes(file);
        let limit = restore_file_limit(&file.role);
        if estimated > limit {
            return Err(XFetchError::Config(format!(
                "refusing to restore '{}': {} bytes exceeds the {} byte limit for role '{}'",
                file.path, estimated, limit, file.role
            )));
        }
        payload_bytes = payload_bytes.saturating_add(estimated);
        if payload_bytes > MAX_RESTORE_PAYLOAD_BYTES {
            return Err(XFetchError::Config(format!(
                "refusing to restore '{}': the decoded backup payload exceeds the {} MiB limit",
                backup_path.display(),
                MAX_RESTORE_PAYLOAD_BYTES / (1024 * 1024)
            )));
        }
        plan.push(PlannedRestore {
            file,
            target,
            confinement,
        });
    }

    let safety = if dry_run {
        None
    } else {
        safety_backup(config_path.clone())?
    };

    let mut restored = Vec::new();
    let mut main_target = None;
    for item in &plan {
        let target = &item.target;
        if item.file.role == "config" {
            main_target = Some(target.clone());
        }
        restored.push(target.display().to_string());
        if dry_run {
            continue;
        }

        if let Some(confinement) = &item.confinement {
            prepare_restore_parent(confinement, target)?;
        } else if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|err| {
                XFetchError::Config(format!("cannot create '{}': {}", parent.display(), err))
            })?;
        }

        let bytes = decode_restore_file(item.file)?;
        crate::atomic_fs::write_atomic(target, &bytes).map_err(|err| {
            XFetchError::Config(format!("cannot write '{}': {}", target.display(), err))
        })?;
    }

    let validation = if dry_run {
        None
    } else {
        main_target
            .as_ref()
            .map(|target| validate_restored_config(target))
    };

    if json {
        return crate::cli::output::print_json(&serde_json::json!({
            "schema_version": SCHEMA_VERSION,
            "backup": backup_path.display().to_string(),
            "dry_run": dry_run,
            "root": root,
            "restored": restored,
            "missing": bundle.missing,
            "safety_backup": safety.as_ref().map(|path| path.display().to_string()),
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
    for path in &restored {
        println!("  {path}");
    }
    if let Some(safety) = &safety {
        runtime::info(format!("Safety backup: {}", safety.display()));
    }
    if let Some(validation) = &validation
        && !validation["valid"].as_bool().unwrap_or(true)
    {
        runtime::info(format!(
            "Warning: the restored config is invalid: {}",
            validation["error"].as_str().unwrap_or("unknown error")
        ));
    }
    Ok(())
}
