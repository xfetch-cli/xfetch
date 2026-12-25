use crate::addons::model::AddonKind;
use std::fs;

/// Writes the sidecar manifest for a prebuilt layer artifact.
pub(super) fn write_layer_manifest(
    kind: AddonKind,
    name: &str,
    manifest: &serde_json::Value,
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
    })
}
