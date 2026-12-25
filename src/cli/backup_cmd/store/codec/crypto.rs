use crate::cli::backup_cmd::ENCRYPTION_MAGIC;

pub(super) fn encrypt_bytes(bytes: &[u8], passphrase: &str) -> Result<Vec<u8>, String> {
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

pub(super) fn decrypt_bytes(bytes: &[u8], passphrase: &str) -> Result<Vec<u8>, String> {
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
