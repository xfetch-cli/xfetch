use crate::cli::backup_cmd::{BackupFile, MAX_ASSET_BYTES, MissingFile};
use std::collections::HashSet;
use std::fs;
use std::path::Path;

use super::entry::{add_file_bytes, add_file_text};

pub(crate) fn add_asset_file(
    files: &mut Vec<BackupFile>,
    missing: &mut Vec<MissingFile>,
    warnings: &mut Vec<String>,
    seen: &mut HashSet<String>,
    role: &str,
    path: &Path,
    name: Option<&str>,
) {
    if seen.contains(&path.display().to_string()) {
        return;
    }
    let metadata = match fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(err) => {
            missing.push(MissingFile {
                role: role.to_string(),
                path: path.display().to_string(),
                reason: err.to_string(),
            });
            return;
        }
    };
    if metadata.len() > MAX_ASSET_BYTES {
        warnings.push(format!(
            "skipping asset '{}' ({} > {} bytes)",
            path.display(),
            metadata.len(),
            MAX_ASSET_BYTES
        ));
        return;
    }
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) => {
            missing.push(MissingFile {
                role: role.to_string(),
                path: path.display().to_string(),
                reason: err.to_string(),
            });
            return;
        }
    };
    if is_text_asset(path)
        && let Ok(text) = String::from_utf8(bytes.clone())
    {
        add_file_text(files, seen, role, path, name, &text);
        return;
    }
    add_file_bytes(files, seen, role, path, name, &bytes);
}

pub(crate) fn is_text_asset(path: &Path) -> bool {
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    !matches!(
        extension.as_str(),
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "ico" | "webp" | "tiff"
    )
}
