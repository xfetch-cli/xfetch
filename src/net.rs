//! Shared network URL policy and bounded fetches.
//!
//! Remote catalogs and theme files are trusted input, so plain HTTP is only
//! allowed for loopback development servers. Everything else must use HTTPS.

use std::io::Read;
use std::time::Duration;

/// Rejects insecure remote HTTP URLs while allowing loopback development.
pub fn require_secure_url(url: &str) -> Result<(), String> {
    if url.starts_with("https://") || !url.contains("://") {
        return Ok(());
    }
    if let Some(rest) = url.strip_prefix("http://") {
        if is_loopback(rest) {
            return Ok(());
        }
        return Err(format!("refusing insecure HTTP URL '{}'; use HTTPS", url));
    }
    Ok(())
}

fn is_loopback(authority_and_path: &str) -> bool {
    let authority = authority_and_path.split('/').next().unwrap_or("");
    let authority = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    let host = if let Some(rest) = authority.strip_prefix('[') {
        rest.split(']').next().unwrap_or("")
    } else {
        authority.split(':').next().unwrap_or("")
    };
    matches!(host, "localhost" | "127.0.0.1" | "::1")
}

/// Fetches `url` as bytes, returning `None` for HTTP 404 and an error for any
/// other non-success status or transport failure.
pub fn fetch_bytes_optional(
    url: &str,
    limit: u64,
    timeout: Duration,
) -> Result<Option<Vec<u8>>, String> {
    require_secure_url(url)?;
    let mut response = ureq::get(url)
        .config()
        .http_status_as_error(false)
        .timeout_global(Some(timeout))
        .build()
        .call()
        .map_err(|err| format!("Failed to fetch '{}': {}", url, err))?;
    let status = response.status().as_u16();
    if status == 404 {
        return Ok(None);
    }
    if !(200..300).contains(&status) {
        return Err(format!("Failed to fetch '{}': HTTP {}", url, status));
    }
    let mut bytes = Vec::new();
    response
        .body_mut()
        .with_config()
        .limit(limit + 1)
        .reader()
        .read_to_end(&mut bytes)
        .map_err(|err| format!("Failed to read '{}': {}", url, err))?;
    if bytes.len() as u64 > limit {
        return Err(format!(
            "Response from '{}' exceeds the {} byte limit",
            url, limit
        ));
    }
    Ok(Some(bytes))
}

/// Fetches `url` as bytes, treating HTTP 404 as an error.
pub fn fetch_bytes(url: &str, limit: u64, timeout: Duration) -> Result<Vec<u8>, String> {
    fetch_bytes_optional(url, limit, timeout)?
        .ok_or_else(|| format!("Failed to fetch '{}': HTTP 404", url))
}

#[cfg(test)]
mod tests;
