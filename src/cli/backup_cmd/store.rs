use super::*;
use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) fn collect_meta(dir: &Path) -> Result<Vec<BackupMeta>, XFetchError> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => {
            return Err(XFetchError::Config(format!(
                "cannot read '{}': {}",
                dir.display(),
                err
            )));
        }
    };

    let mut metas = Vec::new();
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        if !(name.starts_with(BACKUP_PREFIX) || name.starts_with(SAFETY_PREFIX)) {
            continue;
        }
        if !name.ends_with(".json") && !name.ends_with(".json.gz") {
            continue;
        }
        let metadata = entry.metadata().ok();
        let size = metadata.as_ref().map(|meta| meta.len()).unwrap_or(0);
        let compressed = name.ends_with(".gz");
        match load_bundle(&path, None) {
            Ok(bundle) => metas.push(BackupMeta {
                path,
                created_unix: bundle.created_unix,
                created_unix_ms: if bundle.created_unix_ms == 0 {
                    bundle.created_unix * 1000
                } else {
                    bundle.created_unix_ms
                },
                created_utc: bundle.created_utc,
                files: bundle.files.len(),
                missing: bundle.missing.len(),
                size,
                compressed,
            }),
            Err(_) => {
                let created = metadata
                    .and_then(|meta| meta.modified().ok())
                    .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                    .map(|duration| duration.as_secs())
                    .unwrap_or(0);
                metas.push(BackupMeta {
                    path,
                    created_unix: created,
                    created_unix_ms: created * 1000,
                    created_utc: format_utc(created),
                    files: 0,
                    missing: 0,
                    size,
                    compressed,
                });
            }
        }
    }
    Ok(metas)
}

pub(super) fn write_bundle(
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

fn backup_target(
    output: Option<&str>,
    prefix: &str,
    compress: bool,
    encrypt: bool,
) -> Result<PathBuf, XFetchError> {
    let created = now_unix();
    let extension = if encrypt {
        if compress {
            ".json.gz.age"
        } else {
            ".json.age"
        }
    } else if compress {
        ".json.gz"
    } else {
        ".json"
    };
    match output {
        Some(value) => {
            let path = expand_path(value);
            if path.is_dir() || value.ends_with('/') || value.ends_with(std::path::MAIN_SEPARATOR) {
                fs::create_dir_all(&path).map_err(|err| {
                    XFetchError::Config(format!("cannot create '{}': {}", path.display(), err))
                })?;
                Ok(unique_path(&path, prefix, created, extension))
            } else {
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent).map_err(|err| {
                        XFetchError::Config(format!(
                            "cannot create '{}': {}",
                            parent.display(),
                            err
                        ))
                    })?;
                }
                Ok(path)
            }
        }
        None => {
            let dir = default_backup_dir();
            fs::create_dir_all(&dir).map_err(|err| {
                XFetchError::Config(format!("cannot create '{}': {}", dir.display(), err))
            })?;
            Ok(unique_path(&dir, prefix, created, extension))
        }
    }
}

fn unique_path(dir: &Path, prefix: &str, created: u64, extension: &str) -> PathBuf {
    let mut candidate = dir.join(format!("{prefix}{created}{extension}"));
    let mut counter = 1;
    while candidate.exists() {
        candidate = dir.join(format!("{prefix}{created}-{counter}{extension}"));
        counter += 1;
    }
    candidate
}

pub(crate) fn latest_backup() -> Result<PathBuf, XFetchError> {
    latest_in_dir(&default_backup_dir())
}

pub(crate) fn latest_in_dir(dir: &Path) -> Result<PathBuf, XFetchError> {
    let mut metas = collect_meta(dir)?;
    metas.retain(|meta| {
        meta.path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with(BACKUP_PREFIX))
    });
    metas.sort_by_key(|meta| std::cmp::Reverse((meta.created_unix_ms, meta.created_unix)));
    metas
        .into_iter()
        .next()
        .map(|meta| meta.path)
        .ok_or_else(|| XFetchError::NotFound(format!("no backups found in '{}'", dir.display())))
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

pub(super) fn read_passphrase(file: Option<&str>) -> Result<String, XFetchError> {
    read_optional_passphrase(file)?.ok_or_else(|| {
        XFetchError::Usage("set XFETCH_BACKUP_PASSPHRASE or pass --passphrase-file".to_string())
    })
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

pub(super) fn resolve_relative(base: Option<&Path>, value: &str) -> PathBuf {
    let expanded = expand_path(value);
    if expanded.is_absolute() {
        return expanded;
    }
    if let Some(base) = base {
        let candidate = base.join(&expanded);
        if candidate.exists() {
            return candidate;
        }
    }
    expanded
}

pub(crate) fn expand_path(value: &str) -> PathBuf {
    if value == "~" {
        return dirs::home_dir().unwrap_or_else(|| PathBuf::from(value));
    }
    if let Some(rest) = value.strip_prefix("~/")
        && let Some(home) = dirs::home_dir()
    {
        return home.join(rest);
    }
    PathBuf::from(value)
}

pub(super) fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

pub(super) fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

pub(super) fn format_utc(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let remainder = secs % 86_400;
    let (year, month, day) = civil_from_days(days);
    let hour = remainder / 3_600;
    let minute = (remainder % 3_600) / 60;
    let second = remainder % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

pub(super) fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = year + i64::from(month <= 2);
    (year, month as u32, day as u32)
}

pub(super) fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut size = bytes as f64;
    let mut unit = 0usize;
    while size >= 1024.0 && unit + 1 < UNITS.len() {
        size /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{size:.1} {}", UNITS[unit])
    }
}
