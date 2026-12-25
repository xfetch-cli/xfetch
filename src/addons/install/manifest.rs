use crate::addons::model::AddonKind;
use std::fs;

/// Parses a user-supplied sidecar manifest before it is copied into the
/// installation directory.
pub fn parse_manifest(path: &str) -> Result<serde_json::Value, String> {
    let bytes =
        fs::read(path).map_err(|err| format!("Failed to read manifest '{}': {}", path, err))?;
    serde_json::from_slice(&bytes).map_err(|err| format!("Invalid manifest '{}': {}", path, err))
}

pub(super) fn write_sidecar(
    kind: AddonKind,
    name: &str,
    manifest: &serde_json::Value,
    source: Option<&str>,
) -> Result<(), String> {
    let directory = kind.directory();
    fs::create_dir_all(&directory)
        .map_err(|err| format!("Failed to create {} directory: {}", kind.label(), err))?;
    let destination = directory.join(kind.manifest_name(name));
    let bytes = serde_json::to_vec_pretty(manifest)
        .map_err(|err| format!("Failed to serialize manifest: {}", err))?;
    crate::atomic_fs::write_atomic(&destination, &bytes).map_err(|err| {
        format!(
            "Failed to write manifest '{}': {}",
            destination.display(),
            err
        )
    })?;
    if let Some(source) = source {
        crate::runtime::info(format!("Installed manifest '{}'", source));
    }
    Ok(())
}
