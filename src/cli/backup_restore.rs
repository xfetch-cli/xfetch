use super::backup_cmd::{
    BackupFile, MAX_ADDON_BYTES, MAX_ASSET_BYTES, SCHEMA_VERSION, expand_path, latest_backup,
    latest_in_dir, load_bundle, read_optional_passphrase, safety_backup, validate_restored_config,
};
use crate::error::XFetchError;
use crate::runtime;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use std::fs;
use std::path::{Path, PathBuf};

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

struct PlannedRestore<'a> {
    file: &'a BackupFile,
    target: PathBuf,
    confinement: Option<PathBuf>,
}

fn plan_restore_target(
    file: &BackupFile,
    config_override: Option<&Path>,
    default_config: &Path,
    remap_root: Option<&Path>,
    original_root: &Path,
    allowed_root: &Path,
    allow_external_paths: bool,
) -> Result<(PathBuf, Option<PathBuf>), XFetchError> {
    if file.role == "config"
        && let Some(config) = config_override
    {
        return Ok((config.to_path_buf(), None));
    }

    if let Some(root) = remap_root {
        let original = normalize_restore_path(&file.path)?;
        let relative = if original_root.as_os_str().is_empty() {
            original.as_path()
        } else {
            original.strip_prefix(original_root).map_err(|_| {
                XFetchError::Config(format!(
                    "refusing to restore '{}': it is outside the backup config directory",
                    file.path
                ))
            })?
        };
        let relative = sanitize_relative_restore_path(relative)?;
        return Ok((root.join(relative), Some(root.to_path_buf())));
    }

    if file.role == "config" {
        return Ok((
            default_config.to_path_buf(),
            Some(allowed_root.to_path_buf()),
        ));
    }

    let target = normalize_restore_path(&file.path)?;
    if allow_external_paths {
        Ok((target, None))
    } else if target.starts_with(allowed_root) {
        Ok((target, Some(allowed_root.to_path_buf())))
    } else {
        Err(XFetchError::Config(format!(
            "refusing to restore '{}': it is outside '{}'. \
             Use --root <DIR> to remap it, or --allow-external-paths to restore it explicitly.",
            file.path,
            allowed_root.display()
        )))
    }
}

fn backup_original_root(config_path: &str) -> PathBuf {
    let parent = Path::new(config_path)
        .parent()
        .unwrap_or_else(|| Path::new(""));
    normalize_lexical(parent).unwrap_or_default()
}

fn absolute_restore_root(value: &str) -> Result<PathBuf, XFetchError> {
    let path = normalize_lexical(&expand_path(value))
        .ok_or_else(|| XFetchError::Config(format!("invalid restore root '{}'", value)))?;
    if path.is_absolute() {
        return Ok(path);
    }
    std::env::current_dir()
        .map(|cwd| cwd.join(path))
        .map_err(|err| XFetchError::Config(format!("cannot resolve the restore root: {err}")))
}

/// Normalizes `.`/`..` lexically. Returns `None` when `..` escapes the root
/// (or a relative path climbs above its starting point).
fn normalize_lexical(path: &Path) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::Prefix(prefix) => out.push(prefix.as_os_str()),
            std::path::Component::RootDir => out.push(component.as_os_str()),
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                if !out.pop() {
                    return None;
                }
            }
            std::path::Component::Normal(name) => out.push(name),
        }
    }
    Some(out)
}

fn normalize_restore_path(value: &str) -> Result<PathBuf, XFetchError> {
    normalize_lexical(Path::new(value))
        .ok_or_else(|| XFetchError::Config(format!("refusing to restore unsafe path '{}'", value)))
}

fn sanitize_relative_restore_path(path: &Path) -> Result<PathBuf, XFetchError> {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::Normal(name) => out.push(name),
            _ => {
                return Err(XFetchError::Config(format!(
                    "refusing to restore '{}': it contains an unsafe path component",
                    path.display()
                )));
            }
        }
    }
    if out.as_os_str().is_empty() {
        return Err(XFetchError::Config(
            "refusing to restore an empty path".to_string(),
        ));
    }
    Ok(out)
}

fn restore_file_limit(role: &str) -> u64 {
    if role == "addon-artifact" {
        MAX_ADDON_BYTES
    } else {
        MAX_ASSET_BYTES
    }
}

fn estimated_restore_bytes(file: &BackupFile) -> u64 {
    let encoded = file.content.len() as u64;
    if file.encoding.as_deref() == Some("base64") {
        encoded / 4 * 3 + 4
    } else {
        encoded
    }
}

fn decode_restore_file(file: &BackupFile) -> Result<Vec<u8>, XFetchError> {
    let bytes = if file.encoding.as_deref() == Some("base64") {
        BASE64.decode(file.content.as_bytes()).map_err(|err| {
            XFetchError::Config(format!(
                "cannot decode '{}' from the backup: {}",
                file.path, err
            ))
        })?
    } else {
        file.content.as_bytes().to_vec()
    };
    if bytes.len() as u64 > restore_file_limit(&file.role) {
        return Err(XFetchError::Config(format!(
            "refusing to restore '{}': decoded size exceeds the role limit",
            file.path
        )));
    }
    Ok(bytes)
}

/// Creates the target's parent directories while refusing to follow symlinks
/// below the restore root. This keeps a crafted bundle from escaping through a
/// pre-existing symlink inside the config directory.
fn prepare_restore_parent(root: &Path, target: &Path) -> Result<(), XFetchError> {
    let relative = target.strip_prefix(root).map_err(|_| {
        XFetchError::Config(format!(
            "refusing to restore '{}' outside '{}'",
            target.display(),
            root.display()
        ))
    })?;

    fs::create_dir_all(root).map_err(|err| {
        XFetchError::Config(format!("cannot create '{}': {}", root.display(), err))
    })?;
    let root_canon = fs::canonicalize(root).map_err(|err| {
        XFetchError::Config(format!("cannot resolve '{}': {}", root.display(), err))
    })?;

    let mut current = root.to_path_buf();
    if let Some(parent) = relative.parent() {
        for component in parent.components() {
            let std::path::Component::Normal(name) = component else {
                return Err(XFetchError::Config(format!(
                    "refusing to restore '{}' through an unsafe path",
                    target.display()
                )));
            };
            current.push(name);
            match fs::symlink_metadata(&current) {
                Ok(metadata) => {
                    if metadata.file_type().is_symlink() {
                        let resolved = fs::canonicalize(&current).map_err(|err| {
                            XFetchError::Config(format!(
                                "cannot resolve symlink '{}': {}",
                                current.display(),
                                err
                            ))
                        })?;
                        if !resolved.starts_with(&root_canon) {
                            return Err(XFetchError::Config(format!(
                                "refusing to restore '{}': symlink '{}' points outside '{}'",
                                target.display(),
                                current.display(),
                                root.display()
                            )));
                        }
                    } else if !metadata.is_dir() {
                        return Err(XFetchError::Config(format!(
                            "'{}' exists and is not a directory",
                            current.display()
                        )));
                    }
                }
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                    fs::create_dir(&current).map_err(|err| {
                        XFetchError::Config(format!(
                            "cannot create '{}': {}",
                            current.display(),
                            err
                        ))
                    })?;
                }
                Err(err) => {
                    return Err(XFetchError::Config(format!(
                        "cannot inspect '{}': {}",
                        current.display(),
                        err
                    )));
                }
            }
        }
    }
    Ok(())
}
