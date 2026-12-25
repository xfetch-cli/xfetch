use std::path::Path;

/// True for http(s) URLs, which install prebuilt guest artifacts directly.
pub fn is_url(value: &str) -> bool {
    value.starts_with("http://") || value.starts_with("https://")
}

pub fn has_path_separator(name: &str) -> bool {
    name.contains('/') || name.contains('\\')
}

/// Derives a guest name from a prebuilt guest artifact file, stripping the
/// conventional `xfetch-<kind>-` prefix when present.
pub fn name_from_wasm_file(path: &Path, prefix: &str) -> Option<String> {
    let stem = path.file_stem()?.to_str()?;
    let name = stem.strip_prefix(prefix).unwrap_or(stem);
    (!name.is_empty()).then(|| name.to_string())
}
