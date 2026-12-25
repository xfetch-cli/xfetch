//! Guest name derivation from URLs and file paths.

use serde_json::{Value, json};

use crate::addons::runtime::protocol::invoke;
use crate::addons::runtime::provider::{GuestRuntimeProvider, path_extension, providers};

/// Derives a guest name from a URL or file path.
///
/// Providers are asked first (extension-matching ones first); when none is
/// available the core fallback strips query/fragment, takes the last path
/// segment and drops a `.wasm` suffix.
pub fn name_from_path(path: &str) -> Option<String> {
    let providers = providers();
    let extension = path_extension(path);
    for provider in ordered_for_extension(&providers, extension.as_deref()) {
        let Ok(result) = invoke(provider, "name_from_path", json!({ "path": path })) else {
            continue;
        };
        if let Some(name) = result.get("name").and_then(Value::as_str)
            && !name.is_empty()
        {
            return Some(name.to_string());
        }
    }
    fallback_name_from_path(path)
}

fn ordered_for_extension<'a>(
    providers: &'a [GuestRuntimeProvider],
    extension: Option<&str>,
) -> Vec<&'a GuestRuntimeProvider> {
    let Some(extension) = extension else {
        return providers.iter().collect();
    };
    let (matching, rest): (Vec<_>, Vec<_>) = providers
        .iter()
        .partition(|provider| provider.handles_extension(extension));
    matching.into_iter().chain(rest).collect()
}

/// Pure core fallback matching the historical wasm name derivation.
pub fn fallback_name_from_path(path: &str) -> Option<String> {
    let trimmed = path.split(['?', '#']).next().unwrap_or(path);
    let file = trimmed.rsplit('/').next()?;
    let stem = file.strip_suffix(".wasm").unwrap_or(file);
    if stem.is_empty() {
        None
    } else {
        Some(stem.to_string())
    }
}
