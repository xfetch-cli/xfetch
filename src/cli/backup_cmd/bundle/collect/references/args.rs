use crate::cli::backup_cmd::store::resolve_relative;
use crate::cli::backup_cmd::{BackupFile, MissingFile};
use std::collections::HashSet;
use std::path::Path;

use super::super::files::add_asset_file;

pub(crate) fn collect_arg_paths(
    value: &serde_json::Value,
    base: Option<&Path>,
    files: &mut Vec<BackupFile>,
    missing: &mut Vec<MissingFile>,
    warnings: &mut Vec<String>,
    seen: &mut HashSet<String>,
) {
    match value {
        serde_json::Value::String(text) if looks_like_path(text) => {
            let path = resolve_relative(base, text);
            if path.is_file() {
                add_asset_file(files, missing, warnings, seen, "provider-file", &path, None);
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                collect_arg_paths(item, base, files, missing, warnings, seen);
            }
        }
        serde_json::Value::Object(map) => {
            for (key, item) in map {
                if key == "routes" {
                    continue;
                }
                collect_arg_paths(item, base, files, missing, warnings, seen);
            }
        }
        _ => {}
    }
}

fn looks_like_path(value: &str) -> bool {
    if value.starts_with("http://") || value.starts_with("https://") {
        return false;
    }
    value.starts_with('~')
        || value.starts_with('/')
        || value.starts_with("./")
        || value.starts_with("../")
        || [
            ".json", ".jsonc", ".txt", ".png", ".jpg", ".jpeg", ".gif", ".bmp", ".ico", ".webp",
            ".tiff", ".svg",
        ]
        .iter()
        .any(|extension| value.ends_with(extension))
}
