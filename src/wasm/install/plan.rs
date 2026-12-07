use crate::wasm::manifest::{MANIFEST_VERSION, Manifest};
use std::fs;
use std::path::{Path, PathBuf};

/// What the installer should do with a source directory.
#[derive(Debug)]
pub enum SourceAction {
    /// A wasm artifact is ready to install.
    Install(InstallPlan),
    /// Run a build command, then plan again.
    BuildThenInstall { command: String },
    /// Fetch a prebuilt artifact from a URL.
    Download {
        url: String,
        manifest: Option<Manifest>,
    },
    /// Not a wasm source: the caller falls back to the native cargo flow.
    NotWasm,
}

/// A resolved artifact plus its optional manifest.
#[derive(Debug)]
pub struct InstallPlan {
    pub artifact: PathBuf,
    pub manifest_path: Option<PathBuf>,
    pub manifest: Option<Manifest>,
}

/// Inspects a source directory and decides how to install it.
///
/// `label` is `plugin`, `effect`, `extension`, `command` or `layer`; `name`
/// is the guest name.
pub fn plan(dir: &Path, label: &str, name: &str) -> Result<SourceAction, String> {
    let manifest_path = find_source_manifest(dir, label);
    let manifest = match &manifest_path {
        Some(path) => Some(parse_manifest(path)?),
        None => None,
    };

    if let Some(artifact) = find_artifact(dir, label, name, manifest.as_ref()) {
        return Ok(SourceAction::Install(InstallPlan {
            artifact,
            manifest_path,
            manifest,
        }));
    }

    if let Some(manifest) = &manifest
        && let Some(url) = manifest.artifact_url.clone()
    {
        return Ok(SourceAction::Download {
            url,
            manifest: Some(manifest.clone()),
        });
    }

    if let Some(command) = manifest.as_ref().and_then(|m| m.build.clone()) {
        return Ok(SourceAction::BuildThenInstall { command });
    }

    // No manifest and no artifact: only treat the directory as a wasm source
    // when an artifact actually exists, so plain native crates are untouched.
    if manifest.is_some() && declares_wasm(manifest.as_ref()) {
        return Err(format!(
            "Wasm source '{}' declares a wasm runtime but no artifact was found; \
             add an artifact, an artifact_url or a build command",
            dir.display()
        ));
    }

    Ok(SourceAction::NotWasm)
}

/// Derives a guest name from a URL or file path (`foo.wasm` -> `foo`).
pub fn name_from_path(path: &str) -> Option<String> {
    let trimmed = path.split(['?', '#']).next().unwrap_or(path);
    let file = trimmed.rsplit('/').next()?;
    let stem = file.strip_suffix(".wasm").unwrap_or(file);
    if stem.is_empty() {
        None
    } else {
        Some(stem.to_string())
    }
}

/// Source manifest names accepted in a repository directory.
///
/// Only the explicit label names are recognized so an unrelated `<name>.json`
/// file in a native plugin directory can never be mistaken for a manifest.
fn find_source_manifest(dir: &Path, label: &str) -> Option<PathBuf> {
    let candidates = [format!("xfetch-{}.json", label), format!("{}.json", label)];
    candidates
        .iter()
        .map(|candidate| dir.join(candidate))
        .find(|path| path.is_file())
}

/// Parses a source manifest with a helpful error message.
pub(super) fn parse_manifest(path: &Path) -> Result<Manifest, String> {
    let bytes = fs::read(path)
        .map_err(|err| format!("Failed to read manifest '{}': {}", path.display(), err))?;
    let mut manifest: Manifest = serde_json::from_slice(&bytes)
        .map_err(|err| format!("Invalid manifest '{}': {}", path.display(), err))?;
    if manifest.manifest_version == 0 {
        manifest.manifest_version = MANIFEST_VERSION;
    }
    Ok(manifest)
}

/// Resolves the artifact path using the manifest and conventional locations.
fn find_artifact(
    dir: &Path,
    label: &str,
    name: &str,
    manifest: Option<&Manifest>,
) -> Option<PathBuf> {
    if let Some(relative) = manifest.and_then(|m| m.artifact.as_deref()) {
        let candidate = dir.join(relative);
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    let candidates = [
        dir.join(format!("dist/{}.wasm", name)),
        dir.join(format!("{}.wasm", name)),
        dir.join(format!("xfetch-plugin-{}.wasm", name)),
        dir.join(format!("xfetch-effect-{}.wasm", name)),
        dir.join(format!("xfetch-extension-{}.wasm", name)),
        dir.join(format!("xfetch-layer-{}.wasm", name)),
        dir.join(format!("xfetch-command-{}.wasm", name)),
        dir.join(format!("target/wasm32-wasip1/release/{}.wasm", name)),
        dir.join(format!(
            "target/wasm32-wasip1/release/xfetch-{}-{}.wasm",
            label, name
        )),
        dir.join(format!("target/wasm32-wasi/release/{}.wasm", name)),
    ];

    candidates.into_iter().find(|path| path.is_file())
}

/// True when a manifest asks for a wasm runtime.
fn declares_wasm(manifest: Option<&Manifest>) -> bool {
    let Some(manifest) = manifest else {
        return false;
    };
    if manifest.artifact.is_some() || manifest.artifact_url.is_some() || manifest.build.is_some() {
        return true;
    }
    matches!(
        manifest.runtime.as_deref(),
        Some("wasm") | Some("core") | Some("component")
    )
}
