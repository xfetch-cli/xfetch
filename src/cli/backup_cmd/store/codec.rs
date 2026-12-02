use super::paths::backup_target;
use crate::cli::backup_cmd::{
    BackupBundle, ENCRYPTION_MAGIC, MAX_RESTORE_BUNDLE_BYTES, MAX_RESTORE_FILES, SCHEMA_VERSION,
};
use crate::error::XFetchError;
use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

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
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
    }
    Ok(path)
}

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

pub(crate) fn read_optional_passphrase(file: Option<&str>) -> Result<Option<String>, XFetchError> {
    if let Some(file) = file {
        let text = fs::read_to_string(file).map_err(|err| {
            XFetchError::Config(format!("cannot read passphrase '{}': {}", file, err))
        })?;
        let passphrase = text.trim_end_matches(['\r', '\n']).to_string();
        if passphrase.is_empty() {
            return Err(XFetchError::Config(
                "the passphrase file is empty".to_string(),
            ));
        }
        return Ok(Some(passphrase));
    }
    match std::env::var("XFETCH_BACKUP_PASSPHRASE") {
        Ok(passphrase) if !passphrase.is_empty() => Ok(Some(passphrase)),
        _ => Ok(None),
    }
}

pub(crate) fn read_passphrase(file: Option<&str>) -> Result<String, XFetchError> {
    read_optional_passphrase(file)?.ok_or_else(|| {
        XFetchError::Usage("set XFETCH_BACKUP_PASSPHRASE or pass --passphrase-file".to_string())
    })
}

fn gzip_compress(bytes: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(bytes)?;
    encoder.finish()
}

fn gzip_decompress(bytes: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut decoder = GzDecoder::new(bytes).take(MAX_RESTORE_BUNDLE_BYTES + 1);
    let mut output = Vec::new();
    decoder.read_to_end(&mut output)?;
    if output.len() as u64 > MAX_RESTORE_BUNDLE_BYTES {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "decompressed backup exceeds the size limit",
        ));
    }
    Ok(output)
}

fn encrypt_bytes(bytes: &[u8], passphrase: &str) -> Result<Vec<u8>, String> {
    use argon2::{Algorithm, Argon2, Params, Version};
    use chacha20poly1305::aead::{Aead, KeyInit};
    use chacha20poly1305::{XChaCha20Poly1305, XNonce};

    let mut salt = [0u8; 16];
    let mut nonce = [0u8; 24];
    getrandom::fill(&mut salt).map_err(|err| err.to_string())?;
    getrandom::fill(&mut nonce).map_err(|err| err.to_string())?;

    let params = Params::new(19 * 1024, 2, 1, Some(32)).map_err(|err| err.to_string())?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = [0u8; 32];
    argon
        .hash_password_into(passphrase.as_bytes(), &salt, &mut key)
        .map_err(|err| err.to_string())?;

    let cipher = XChaCha20Poly1305::new_from_slice(&key).map_err(|err| err.to_string())?;
    let nonce = XNonce::try_from(&nonce[..]).map_err(|_| "invalid nonce".to_string())?;
    let ciphertext = cipher
        .encrypt(&nonce, bytes)
        .map_err(|err| err.to_string())?;

    let mut output =
        Vec::with_capacity(ENCRYPTION_MAGIC.len() + salt.len() + nonce.len() + ciphertext.len());
    output.extend_from_slice(ENCRYPTION_MAGIC);
    output.extend_from_slice(&salt);
    output.extend_from_slice(&nonce);
    output.extend_from_slice(&ciphertext);
    Ok(output)
}

fn decrypt_bytes(bytes: &[u8], passphrase: &str) -> Result<Vec<u8>, String> {
    use argon2::{Algorithm, Argon2, Params, Version};
    use chacha20poly1305::aead::{Aead, KeyInit};
    use chacha20poly1305::{XChaCha20Poly1305, XNonce};

    if !bytes.starts_with(ENCRYPTION_MAGIC) {
        return Err("not an encrypted xfetch backup".to_string());
    }
    let header = ENCRYPTION_MAGIC.len();
    let salt_end = header + 16;
    let nonce_end = salt_end + 24;
    if bytes.len() < nonce_end + 16 {
        return Err("encrypted backup is truncated".to_string());
    }
    let salt = &bytes[header..salt_end];
    let nonce = &bytes[salt_end..nonce_end];
    let ciphertext = &bytes[nonce_end..];

    let params = Params::new(19 * 1024, 2, 1, Some(32)).map_err(|err| err.to_string())?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = [0u8; 32];
    argon
        .hash_password_into(passphrase.as_bytes(), salt, &mut key)
        .map_err(|err| err.to_string())?;

    let cipher = XChaCha20Poly1305::new_from_slice(&key).map_err(|err| err.to_string())?;
    let nonce = XNonce::try_from(nonce).map_err(|_| "invalid nonce".to_string())?;
    cipher
        .decrypt(&nonce, ciphertext)
        .map_err(|_| "decryption failed".to_string())
}
