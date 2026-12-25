use super::super::paths::backup_target;
use super::crypto::encrypt_bytes;
use super::gzip::gzip_compress;
use crate::cli::backup_cmd::BackupBundle;
use crate::error::XFetchError;
use std::path::PathBuf;

pub(crate) fn write_bundle(
    bundle: &BackupBundle,
    output: Option<&str>,
    prefix: &str,
    compress: bool,
    encrypt: bool,
    passphrase: Option<&str>,
) -> Result<PathBuf, XFetchError> {
    let path = backup_target(output, prefix, compress, encrypt)?;
    let text = serde_json::to_string_pretty(bundle)
        .map_err(|err| XFetchError::Config(format!("cannot serialize backup: {err}")))?;
    let mut bytes = if compress {
        gzip_compress(text.as_bytes())
            .map_err(|err| XFetchError::Config(format!("cannot compress backup: {err}")))?
    } else {
        text.into_bytes()
    };
    if encrypt {
        let passphrase = passphrase.ok_or_else(|| {
            XFetchError::Usage(
                "encrypted backups need a passphrase via --passphrase-file or XFETCH_BACKUP_PASSPHRASE"
                    .to_string(),
            )
        })?;
        bytes = encrypt_bytes(&bytes, passphrase)
            .map_err(|err| XFetchError::Config(format!("cannot encrypt backup: {err}")))?;
    }
    crate::atomic_fs::write_atomic(&path, &bytes).map_err(|err| {
        XFetchError::Config(format!("cannot write '{}': {}", path.display(), err))
    })?;
    #[cfg(unix)]
    {
        use std::fs;
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
    }
    Ok(path)
}
