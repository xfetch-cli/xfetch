//! Unix prebuilt archive extraction and in-place replacement.

use super::super::platform::binary_name;
use std::fs;
use std::io::Cursor;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// Extracts the `xfetch` entry from the release tarball into a temporary file.
pub(super) fn extract_binary(bytes: &[u8], dir: &Path) -> Result<PathBuf, String> {
    let decoder = flate2::read::GzDecoder::new(Cursor::new(bytes));
    let mut archive = tar::Archive::new(decoder);
    let tmp = dir.join(format!(".xfetch-update-{}", std::process::id()));

    let entries = archive
        .entries()
        .map_err(|err| format!("Invalid release archive: {}", err))?;
    for entry in entries {
        let mut entry = entry.map_err(|err| format!("Invalid archive entry: {}", err))?;
        let path = entry
            .path()
            .map_err(|err| format!("Invalid archive path: {}", err))?;
        if path.file_name().and_then(|name| name.to_str()) != Some(binary_name()) {
            continue;
        }

        let mut file = fs::File::create(&tmp)
            .map_err(|err| format!("Cannot create '{}': {}", tmp.display(), err))?;
        std::io::copy(&mut entry, &mut file)
            .map_err(|err| format!("Failed to extract the binary: {}", err))?;
        let _ = file.sync_all();
        fs::set_permissions(&tmp, fs::Permissions::from_mode(0o755))
            .map_err(|err| format!("Cannot mark '{}' executable: {}", tmp.display(), err))?;
        return Ok(tmp);
    }

    let _ = fs::remove_file(&tmp);
    Err("The release archive does not contain the xfetch binary".to_string())
}

/// Keeps one backup and moves the new binary into place atomically.
pub(super) fn replace_binary(target_dir: &Path, new_binary: &Path) -> Result<PathBuf, String> {
    let target = target_dir.join(binary_name());
    let backup = target_dir.join("xfetch.bak");

    if target.exists() {
        fs::copy(&target, &backup)
            .map_err(|err| format!("Cannot back up '{}': {}", target.display(), err))?;
    }

    fs::rename(new_binary, &target)
        .map_err(|err| format!("Cannot replace '{}': {}", target.display(), err))?;

    Ok(target)
}

#[cfg(test)]
mod tests;
