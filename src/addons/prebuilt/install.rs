use crate::addons::catalog::CatalogEntry;
use crate::addons::model::AddonKind;
use crate::hash::normalize_sha256;

use super::artifact::PrebuiltArtifact;
use super::manifest::write_layer_manifest;
use super::native::install_native;

/// Downloads and installs `artifact`, then records the install receipt.
///
/// `sha256_override` is the `--sha256` CLI value and takes precedence over the
/// digest published with the artifact.
pub fn install(
    kind: AddonKind,
    name: &str,
    entry: &CatalogEntry,
    artifact: &PrebuiltArtifact,
    sha256_override: Option<&str>,
) -> Result<(), String> {
    install_artifact(kind, name, artifact, sha256_override)?;
    if let Err(err) = crate::addons::receipt::record(
        kind,
        name,
        crate::addons::receipt::RecordInfo {
            source: "catalog",
            repo: entry.repo.as_deref(),
            source_path: entry.path.as_deref(),
            reference: None,
            catalog: Some(entry),
            method: crate::addons::receipt::InstallMethod::Prebuilt,
        },
    ) {
        crate::runtime::warn(format!(
            "Installed {} '{}' but the install receipt could not be written: {}",
            kind.label(),
            name,
            err
        ));
    }
    Ok(())
}

/// Downloads and installs `artifact` without writing the install receipt.
///
/// Used by `update`, which records the receipt itself so it can preserve the
/// original install origin and roll back on a receipt failure.
pub(crate) fn install_artifact(
    kind: AddonKind,
    name: &str,
    artifact: &PrebuiltArtifact,
    sha256_override: Option<&str>,
) -> Result<(), String> {
    crate::install_support::validate_guest_name(name)?;
    match artifact {
        PrebuiltArtifact::External(external) => {
            crate::addons::runtime::prebuilt_install(
                external,
                name,
                kind.label(),
                sha256_override,
                &kind.directory(),
                kind.prefix(),
            )?;
            kind.remove_native_artifact(name);
        }
        PrebuiltArtifact::Native {
            url,
            sha256,
            target,
            manifest,
        } => {
            let expected = expected_sha(sha256_override, sha256)?;
            install_native(kind, name, url, &expected, target, &kind.directory())?;
            kind.remove_wasm_artifact(name);
            if kind == AddonKind::Layer
                && let Some(manifest) = manifest
            {
                write_layer_manifest(kind, name, manifest)?;
            }
        }
    }
    Ok(())
}

pub(super) fn expected_sha(
    override_value: Option<&str>,
    published: &str,
) -> Result<String, String> {
    match override_value {
        Some(value) => normalize_sha256(value),
        None => Ok(published.to_string()),
    }
}
