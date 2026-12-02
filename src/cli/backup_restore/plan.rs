use super::paths::{normalize_restore_path, sanitize_relative_restore_path};
use crate::cli::backup_cmd::{BackupFile, MAX_ADDON_BYTES, MAX_ASSET_BYTES};
use crate::error::XFetchError;
use std::path::{Path, PathBuf};

pub(super) struct PlannedRestore<'a> {
    pub(super) file: &'a BackupFile,
    pub(super) target: PathBuf,
    pub(super) confinement: Option<PathBuf>,
}

pub(super) fn plan_restore_target(
    file: &BackupFile,
    config_override: Option<&Path>,
    default_config: &Path,
    remap_root: Option<&Path>,
    original_root: &Path,
    allowed_root: &Path,
    allow_external_paths: bool,
) -> Result<(PathBuf, Option<PathBuf>), XFetchError> {
    if file.role == "config"
        && let Some(config) = config_override
    {
        return Ok((config.to_path_buf(), None));
    }

    if let Some(root) = remap_root {
        let original = normalize_restore_path(&file.path)?;
        let relative = if original_root.as_os_str().is_empty() {
            original.as_path()
        } else {
            original.strip_prefix(original_root).map_err(|_| {
                XFetchError::Config(format!(
                    "refusing to restore '{}': it is outside the backup config directory",
                    file.path
                ))
            })?
        };
        let relative = sanitize_relative_restore_path(relative)?;
        return Ok((root.join(relative), Some(root.to_path_buf())));
    }

    if file.role == "config" {
        return Ok((
            default_config.to_path_buf(),
            Some(allowed_root.to_path_buf()),
        ));
    }

    let target = normalize_restore_path(&file.path)?;
    if allow_external_paths {
        Ok((target, None))
    } else if target.starts_with(allowed_root) {
        Ok((target, Some(allowed_root.to_path_buf())))
    } else {
        Err(XFetchError::Config(format!(
            "refusing to restore '{}': it is outside '{}'. \
             Use --root <DIR> to remap it, or --allow-external-paths to restore it explicitly.",
            file.path,
            allowed_root.display()
        )))
    }
}

pub(super) fn restore_file_limit(role: &str) -> u64 {
    if role == "addon-artifact" {
        MAX_ADDON_BYTES
    } else {
        MAX_ASSET_BYTES
    }
}

pub(super) fn estimated_restore_bytes(file: &BackupFile) -> u64 {
    let encoded = file.content.len() as u64;
    if file.encoding.as_deref() == Some("base64") {
        encoded / 4 * 3 + 4
    } else {
        encoded
    }
}
