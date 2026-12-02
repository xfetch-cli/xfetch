use crate::addons::model::AddonKind;
use std::fs;
use std::path::{Path, PathBuf};

use super::receipt_helpers::title;

/// Restores the previous artifact saved by the last update.
pub fn rollback(kind: AddonKind, name: &str) -> Result<(), String> {
    let path = kind
        .installed_path(name)
        .ok_or_else(|| format!("{} '{}' is not installed.", title(kind), name))?;
    let backup = backup_path(&path);
    if !backup.is_file() {
        return Err(format!(
            "No previous version for {} '{}' (expected '{}').",
            kind.label(),
            name,
            backup.display()
        ));
    }
    crate::atomic_fs::copy_atomic(&backup, &path)
        .map_err(|err| format!("Failed to restore '{}': {}", path.display(), err))?;

    if crate::wasm::is_wasm_file(&path) {
        restore_if_present(kind, &kind.directory().join(kind.manifest_name(name)))?;
    }
    restore_if_present(kind, &kind.receipt_path(name))?;

    Ok(())
}

fn restore_if_present(kind: AddonKind, path: &Path) -> Result<(), String> {
    let backup = kind.backup_path(path);
    if backup.is_file() {
        crate::atomic_fs::copy_atomic(&backup, path)
            .map_err(|err| format!("Failed to restore '{}': {}", path.display(), err))?;
    }
    Ok(())
}

pub(super) fn backup_installed(kind: AddonKind, name: &str) -> Result<(), String> {
    let Some(path) = kind.installed_path(name) else {
        return Ok(());
    };
    let backup = backup_path(&path);
    fs::copy(&path, &backup)
        .map_err(|err| format!("Failed to back up '{}': {}", path.display(), err))?;

    if crate::wasm::is_wasm_file(&path) {
        backup_if_present(kind, &kind.directory().join(kind.manifest_name(name)))?;
    }
    backup_if_present(kind, &kind.receipt_path(name))?;
    Ok(())
}

fn backup_if_present(kind: AddonKind, path: &Path) -> Result<(), String> {
    if path.is_file() {
        fs::copy(path, kind.backup_path(path))
            .map_err(|err| format!("Failed to back up '{}': {}", path.display(), err))?;
    }
    Ok(())
}

pub(crate) fn backup_path(path: &Path) -> PathBuf {
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("addon");
    path.with_file_name(format!("{}.bak", file_name))
}
