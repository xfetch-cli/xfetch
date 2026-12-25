//! Provider discovery from the layers directory and artifact matching.

use std::fs;
use std::io::Read;
use std::path::Path;

use super::manifest::{GuestRuntimeProvider, parse_manifest_value};

const MAGIC_READ_LIMIT: usize = 8;
const MANIFEST_PREFIX: &str = "xfetch-layer-";
const MANIFEST_SUFFIX: &str = ".json";

/// Installed guest runtime providers discovered from layer manifest sidecars.
///
/// Malformed manifests and manifests without a valid `guest_runtime` block are
/// skipped. A provider is still listed when its binary is missing so artifact
/// detection and runtime attribution keep working.
pub fn providers() -> Vec<GuestRuntimeProvider> {
    let directory = crate::layers::default_layer_dir();
    let Ok(entries) = fs::read_dir(&directory) else {
        return Vec::new();
    };
    let mut providers = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(filename) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let Some(fallback_layer) = layer_from_manifest_filename(filename) else {
            continue;
        };
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        if let Some(provider) = parse_manifest_value(&value, &fallback_layer) {
            providers.push(provider);
        }
    }
    providers.sort_by(|left, right| {
        left.layer
            .cmp(&right.layer)
            .then_with(|| left.id.cmp(&right.id))
    });
    providers
}

/// Provider whose declared magic prefix matches the start of `path`.
pub fn provider_for_path(path: &Path) -> Option<GuestRuntimeProvider> {
    let prefix = read_prefix(path)?;
    providers()
        .into_iter()
        .find(|provider| provider.handles_magic(&prefix))
}

fn read_prefix(path: &Path) -> Option<Vec<u8>> {
    let mut take = fs::File::open(path).ok()?.take(MAGIC_READ_LIMIT as u64);
    let mut prefix = Vec::with_capacity(MAGIC_READ_LIMIT);
    take.read_to_end(&mut prefix).ok()?;
    Some(prefix)
}

/// Layer name derived from an `xfetch-layer-<name>.json` manifest filename.
///
/// Install temporary files (`.install.json`) and backups (`.bak`) are ignored.
pub fn layer_from_manifest_filename(filename: &str) -> Option<String> {
    if filename.ends_with(".install.json") || filename.ends_with(".bak") {
        return None;
    }
    let rest = filename.strip_prefix(MANIFEST_PREFIX)?;
    let layer = rest.strip_suffix(MANIFEST_SUFFIX)?;
    if layer.is_empty() || layer.contains(".bak") {
        return None;
    }
    Some(layer.to_string())
}

/// Extension of the path portion of `path`; query and fragment are ignored.
pub fn path_extension(path: &str) -> Option<String> {
    let trimmed = path.split(['?', '#']).next().unwrap_or(path);
    let file = trimmed.rsplit('/').next()?;
    let (_, extension) = file.rsplit_once('.')?;
    let extension = extension.trim();
    if extension.is_empty() {
        None
    } else {
        Some(extension.to_ascii_lowercase())
    }
}
