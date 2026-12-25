use crate::addons::model::AddonKind;
use std::fs;
use std::path::{Path, PathBuf};

/// Backs up every installed artifact, sidecar and receipt before an update.
///
/// Both runtimes are snapshotted because the update may install the other one
/// and the previous runtime must remain restorable.
pub(crate) fn backup_installed(kind: AddonKind, name: &str) -> Result<(), String> {
    let directory = kind.directory();
    let native = directory.join(kind.binary_name(name));
    let wasm = directory.join(kind.wasm_name(name));
    let manifest = directory.join(kind.manifest_name(name));

    for path in [&native, &wasm] {
        if path.is_file() {
            fs::copy(path, backup_path(path))
                .map_err(|err| format!("Failed to back up '{}': {}", path.display(), err))?;
        }
    }

    if wasm.is_file() {
        backup_if_present(kind, &manifest)?;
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
