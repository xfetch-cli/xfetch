use super::crypto::decrypt_bytes;
use super::gzip::gzip_decompress;
use crate::cli::backup_cmd::{
    BackupBundle, ENCRYPTION_MAGIC, MAX_RESTORE_BUNDLE_BYTES, MAX_RESTORE_FILES, SCHEMA_VERSION,
};
use crate::error::XFetchError;
use std::fs;
use std::path::Path;

pub(crate) fn load_bundle(
    path: &Path,
    passphrase: Option<&str>,
) -> Result<BackupBundle, XFetchError> {
    let metadata = fs::metadata(path)
        .map_err(|err| XFetchError::Config(format!("cannot read '{}': {}", path.display(), err)))?;
    if metadata.len() > MAX_RESTORE_BUNDLE_BYTES {
        return Err(XFetchError::Config(format!(
            "refusing to read '{}': the backup file exceeds the {} MiB limit",
            path.display(),
            MAX_RESTORE_BUNDLE_BYTES / (1024 * 1024)
        )));
    }
    let mut bytes = fs::read(path)
        .map_err(|err| XFetchError::Config(format!("cannot read '{}': {}", path.display(), err)))?;
    if bytes.starts_with(ENCRYPTION_MAGIC) {
        let passphrase = passphrase.ok_or_else(|| {
            XFetchError::Config(
                "this backup is encrypted; pass --passphrase-file or set XFETCH_BACKUP_PASSPHRASE"
                    .to_string(),
            )
        })?;
        bytes = decrypt_bytes(&bytes, passphrase).map_err(|err| {
            XFetchError::Config(format!("cannot decrypt '{}': {}", path.display(), err))
        })?;
    }
    if bytes.len() as u64 > MAX_RESTORE_BUNDLE_BYTES {
        return Err(XFetchError::Config(format!(
            "refusing to read '{}': the decoded backup exceeds the {} MiB limit",
            path.display(),
            MAX_RESTORE_BUNDLE_BYTES / (1024 * 1024)
        )));
    }
    let bytes = if bytes.starts_with(&[0x1f, 0x8b]) {
        gzip_decompress(&bytes).map_err(|err| {
            XFetchError::Config(format!("cannot decompress '{}': {}", path.display(), err))
        })?
    } else {
        bytes
    };
    if bytes.len() as u64 > MAX_RESTORE_BUNDLE_BYTES {
        return Err(XFetchError::Config(format!(
            "refusing to read '{}': the decompressed backup exceeds the {} MiB limit",
            path.display(),
            MAX_RESTORE_BUNDLE_BYTES / (1024 * 1024)
        )));
    }
    let bundle: BackupBundle = serde_json::from_slice(&bytes).map_err(|err| {
        XFetchError::Config(format!(
            "'{}' is not a valid xfetch backup: {}",
            path.display(),
            err
        ))
    })?;
    if bundle.schema_version != SCHEMA_VERSION {
        return Err(XFetchError::Config(format!(
            "unsupported backup schema version {} (expected {})",
            bundle.schema_version, SCHEMA_VERSION
        )));
    }
    if bundle.files.len() > MAX_RESTORE_FILES {
        return Err(XFetchError::Config(format!(
            "refusing to read '{}': the backup declares {} files (limit {})",
            path.display(),
            bundle.files.len(),
            MAX_RESTORE_FILES
        )));
    }
    Ok(bundle)
}
