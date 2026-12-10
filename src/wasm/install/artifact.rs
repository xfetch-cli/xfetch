use super::plan::{InstallPlan, parse_manifest};
use super::util::expected_sha256;
use crate::hash::verify_sha256;
use crate::wasm::detect::is_wasm_file;
use std::fs;
use std::path::Path;

/// Copies an installed plan into the destination directory.
///
/// When a digest is supplied by `--sha256` or the plan's manifest, the artifact
/// bytes are verified before the destination directory is created or any file
/// is replaced.
pub fn install(
    mut plan: InstallPlan,
    sha256: Option<&str>,
    dest_dir: &Path,
    prefix: &str,
    name: &str,
    label: &str,
) -> Result<(), String> {
    let expected = expected_sha256(sha256, plan.manifest.as_ref())?;

    // Persist a CLI-supplied pin in the installed sidecar when one is written.
    if let (Some(manifest), Some(hash)) = (plan.manifest.as_mut(), expected.as_ref()) {
        manifest.sha256 = Some(hash.clone());
    }

    // With a digest, read the artifact exactly once and keep those bytes: the
    // verified buffer is what gets written, so swapping the path after the
    // check cannot bypass verification.
    let verified_bytes = match expected.as_deref() {
        Some(expected) => {
            let bytes = fs::read(&plan.artifact).map_err(|err| {
                format!(
                    "Failed to read artifact '{}' for SHA-256 verification: {}",
                    plan.artifact.display(),
                    err
                )
            })?;
            verify_sha256(&bytes, expected).map_err(|err| {
                format!(
                    "Refusing to install wasm {} '{}' from '{}': {}",
                    label,
                    name,
                    plan.artifact.display(),
                    err
                )
            })?;
            if bytes
                .get(..8)
                .and_then(crate::wasm::detect::kind_from_header)
                .is_none()
            {
                return Err(format!(
                    "Artifact '{}' is not a WebAssembly binary",
                    plan.artifact.display()
                ));
            }
            crate::runtime::info(format!("Verified SHA-256 {}", expected));
            Some(bytes)
        }
        None => {
            if !is_wasm_file(&plan.artifact) {
                return Err(format!(
                    "Artifact '{}' is not a WebAssembly binary",
                    plan.artifact.display()
                ));
            }
            None
        }
    };

    fs::create_dir_all(dest_dir)
        .map_err(|err| format!("Failed to create {} directory: {}", label, err))?;

    let wasm_dest = dest_dir.join(format!("{}{}.wasm", prefix, name));
    if let Some(bytes) = &verified_bytes {
        crate::atomic_fs::write_atomic(&wasm_dest, bytes).map_err(|err| {
            format!(
                "Failed to write verified wasm artifact '{}': {}",
                plan.artifact.display(),
                err
            )
        })?;
    } else {
        crate::atomic_fs::copy_atomic(&plan.artifact, &wasm_dest).map_err(|err| {
            format!(
                "Failed to copy wasm artifact '{}': {}",
                plan.artifact.display(),
                err
            )
        })?;
    }

    if let (Some(manifest_path), Some(manifest)) = (&plan.manifest_path, &plan.manifest) {
        let sidecar = dest_dir.join(format!("{}{}.json", prefix, name));
        crate::atomic_fs::write_atomic(
            &sidecar,
            &serde_json::to_vec_pretty(manifest)
                .map_err(|err| format!("Failed to serialize manifest: {}", err))?,
        )
        .map_err(|err| format!("Failed to write manifest '{}': {}", sidecar.display(), err))?;
        crate::runtime::info(format!("Installed manifest '{}'", manifest_path.display()));
    }

    crate::runtime::info(format!(
        "Installed wasm {} '{}' to {}",
        label,
        name,
        wasm_dest.display()
    ));
    Ok(())
}

/// Installs a single `.wasm` file chosen by the user.
///
/// `sha256` is enforced against the local file bytes before any write.
pub fn install_file(
    artifact: &Path,
    sha256: Option<&str>,
    dest_dir: &Path,
    prefix: &str,
    name: &str,
    label: &str,
) -> Result<(), String> {
    let manifest_path = crate::wasm::manifest::sidecar_path(artifact).filter(|path| path.is_file());
    let manifest = match &manifest_path {
        Some(path) => Some(parse_manifest(path)?),
        None => None,
    };

    install(
        InstallPlan {
            artifact: artifact.to_path_buf(),
            manifest_path,
            manifest,
        },
        sha256,
        dest_dir,
        prefix,
        name,
        label,
    )
}
