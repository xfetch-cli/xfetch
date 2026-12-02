use super::*;

// Accepts https and local sources.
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

// Rejects plain http remotes.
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
