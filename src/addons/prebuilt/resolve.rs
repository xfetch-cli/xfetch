use crate::addons::catalog::CatalogEntry;
use crate::addons::model::AddonKind;
use crate::hash::normalize_sha256;

use super::artifact::PrebuiltArtifact;
use super::index::{fetch_artifacts, fetch_layer_manifest};
use super::repo::{default_repo, raw_base, repo_file_url, safe_repo_path};
use super::targets::host_target_keys;

/// Resolves the prebuilt artifact advertised for `entry`, if any.
///
/// Returns `Ok(None)` when the repository simply does not publish an artifact
/// for this addon/platform. Invalid or unsafe metadata is an error.
pub fn resolve(kind: AddonKind, entry: &CatalogEntry) -> Result<Option<PrebuiltArtifact>, String> {
    let Some(path) = entry.path.as_deref().filter(|path| !path.trim().is_empty()) else {
        return Ok(None);
    };
    let Some(repo) = entry.repo.clone().or_else(|| default_repo(kind)) else {
        return Ok(None);
    };
    let reference = entry.reference.as_deref().unwrap_or("main");
    let path = safe_repo_path(path)?;
    let label = kind.label();
    let runtime = entry.runtime.as_deref();

    if runtime != Some("native")
        && let Some(external) =
            crate::addons::runtime::prebuilt_resolve(label, &repo, reference, &path)?
    {
        return Ok(Some(PrebuiltArtifact::External(external)));
    }

    if matches!(runtime, Some("native")) || runtime.is_none() {
        let Some(base) = raw_base(&repo, reference) else {
            return Ok(None);
        };
        let url = repo_file_url(&base, &path, "xfetch-artifacts.json");
        if let Some(artifacts) = fetch_artifacts(&url)? {
            if artifacts.schema_version != 1 {
                return Err(format!(
                    "Unsupported artifact index schema version {} in '{}'",
                    artifacts.schema_version, url
                ));
            }
            for target in host_target_keys() {
                if let Some(artifact) = artifacts.artifacts.get(&target) {
                    let sha256 = normalize_sha256(&artifact.sha256)?;
                    crate::net::require_secure_url(&artifact.url)?;
                    let manifest = if kind == AddonKind::Layer {
                        let manifest_url = repo_file_url(&base, &path, "xfetch-layer.json");
                        fetch_layer_manifest(&manifest_url)?
                    } else {
                        None
                    };
                    return Ok(Some(PrebuiltArtifact::Native {
                        url: artifact.url.clone(),
                        sha256,
                        target,
                        manifest,
                    }));
                }
            }
        }
    }

    Ok(None)
}
