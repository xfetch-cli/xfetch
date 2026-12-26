use crate::addons::model::AddonKind;
use crate::install_support::validate_guest_name;
use std::fs;
use std::path::Path;

/// Derives the installed name from a local path, URL or remote shorthand.
///
/// The installer uses the same conventions, so this keeps the post-install
/// guidance and `info` commands aligned with the actual installed files.
pub fn infer_name(
    kind: AddonKind,
    source: &str,
    name_override: Option<&str>,
) -> Result<String, String> {
    if let Some(name) = name_override {
        validate_guest_name(name)?;
        return Ok(name.to_string());
    }

    if is_url(source) {
        let raw = crate::addons::runtime::name_from_path(source)
            .ok_or_else(|| format!("Cannot derive a name from URL '{}'", source))?;
        let name = strip_prefix(kind, &raw);
        validate_guest_name(&name)?;
        return Ok(name);
    }

    let path = Path::new(source);
    if path.is_dir() {
        let canonical = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let name = canonical
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| format!("Cannot derive a name from '{}'", source))?;
        validate_guest_name(name)?;
        return Ok(name.to_string());
    }

    if path.is_file() {
        let file_name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| format!("Cannot derive a name from '{}'", source))?;
        let stem = file_name.strip_suffix(".wasm").unwrap_or(file_name);
        let name = strip_target_suffix(kind, strip_prefix(kind, stem));
        validate_guest_name(&name)?;
        return Ok(name);
    }

    // Remote repository paths and non-existent path-like sources install
    // under the final path component. Apply the same suffix/prefix rules used
    // for existing files so a dry-run path and the installed name agree.
    let last = source.rsplit(['/', '\\']).next().unwrap_or(source);
    let stem = last.strip_suffix(".wasm").unwrap_or(last);
    let name = strip_target_suffix(kind, strip_prefix(kind, stem));
    validate_guest_name(&name)?;
    Ok(name)
}

fn strip_prefix(kind: AddonKind, value: &str) -> String {
    let stripped = value.strip_prefix(kind.prefix()).unwrap_or(value);
    stripped
        .strip_suffix(".wasm")
        .unwrap_or(stripped)
        .to_string()
}

/// Windows layer release assets are named `xfetch-layer-<name>-<target-triple>`
/// (for example `xfetch-layer-wasm-x86_64-pc-windows-msvc`); drop the host
/// triple so installing a downloaded asset infers the layer name. Other
/// platforms keep the previous naming behavior unchanged.
fn strip_target_suffix(kind: AddonKind, name: String) -> String {
    #[cfg(windows)]
    if kind == AddonKind::Layer {
        for triple in crate::addons::prebuilt::host_target_keys() {
            if let Some(stripped) = name.strip_suffix(&format!("-{triple}"))
                && !stripped.is_empty()
            {
                return stripped.to_string();
            }
        }
    }
    #[cfg(not(windows))]
    let _ = kind;
    name
}

pub(super) fn is_url(value: &str) -> bool {
    value.starts_with("http://") || value.starts_with("https://")
}
