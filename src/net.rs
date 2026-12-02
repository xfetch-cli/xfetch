//! Shared network URL policy.
//!
//! Remote catalogs and theme files are trusted input, so plain HTTP is only
//! allowed for loopback development servers. Everything else must use HTTPS.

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_https_and_local_sources() {
        for url in [
            "https://raw.githubusercontent.com/xfetch-cli/themes/main/index.json",
            "http://localhost:8000/logos.json",
            "http://127.0.0.1:8080/index.json",
            "http://[::1]:9000/x",
            "./local/index.json",
        ] {
            assert!(require_secure_url(url).is_ok(), "rejected {url}");
        }
    }

    #[test]
    fn rejects_plain_http_remotes() {
        for url in [
            "http://example.com/catalog.json",
            "http://192.168.1.10/catalog.json",
            "http://xfetch.example/themes/index.json",
            "http://127.0.0.1:80@evil.example/themes.json",
        ] {
            assert!(require_secure_url(url).is_err(), "accepted {url}");
        }
    }
}
