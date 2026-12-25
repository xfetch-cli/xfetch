use crate::addons::model::AddonKind;
use std::fs;
use std::path::Path;

use super::backup_path;

/// Restores the previous artifact saved by the last update.
///
/// Updates may switch the addon runtime (native <-> wasm), so the restore
/// target is chosen from the receipt backup first and from whichever `.bak`
/// artifact exists second. The artifact of the runtime that was not restored
/// is removed so it cannot shadow the restored one.
pub fn rollback(kind: AddonKind, name: &str) -> Result<(), String> {
    let directory = kind.directory();
    let native = directory.join(kind.binary_name(name));
    let wasm = directory.join(kind.wasm_name(name));
    let manifest = directory.join(kind.manifest_name(name));
    let receipt = kind.receipt_path(name);

    let native_backup = backup_path(&native);
    let wasm_backup = backup_path(&wasm);

    let (artifact, backup) = match previous_runtime(kind, name) {
        Some("wasm") if wasm_backup.is_file() => (wasm.clone(), wasm_backup.clone()),
        Some("native") if native_backup.is_file() => (native.clone(), native_backup.clone()),
        _ if wasm_backup.is_file() => (wasm.clone(), wasm_backup.clone()),
        _ if native_backup.is_file() => (native.clone(), native_backup.clone()),
        _ => {
            return Err(format!(
                "No previous version for {} '{}' (no '.bak' artifact found in '{}').",
                kind.label(),
                name,
                directory.display()
            ));
        }
    };

    crate::atomic_fs::copy_atomic(&backup, &artifact)
        .map_err(|err| format!("Failed to restore '{}': {}", artifact.display(), err))?;

    if artifact == wasm {
        let _ = fs::remove_file(&native);
        restore_if_present(kind, &manifest)?;
    } else {
        let _ = fs::remove_file(&wasm);
        let _ = fs::remove_file(&manifest);
    }
    restore_if_present(kind, &receipt)?;

    Ok(())
}

/// Reads the runtime recorded in the receipt backup, if any.
fn previous_runtime(kind: AddonKind, name: &str) -> Option<&'static str> {
    let path = kind.backup_path(&kind.receipt_path(name));
    let text = fs::read_to_string(path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    match value.get("runtime").and_then(|runtime| runtime.as_str()) {
        Some("wasm") => Some("wasm"),
        Some("native") => Some("native"),
        _ => None,
    }
}

fn restore_if_present(kind: AddonKind, path: &Path) -> Result<(), String> {
    let backup = kind.backup_path(path);
    if backup.is_file() {
        crate::atomic_fs::copy_atomic(&backup, path)
            .map_err(|err| format!("Failed to restore '{}': {}", path.display(), err))?;
    }
    Ok(())
}
