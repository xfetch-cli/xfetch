use super::*;
use semver::Version;

const FIXTURE: &str = r#"{
    "tag_name": "v1.2.3",
    "html_url": "https://github.com/xfetch-cli/xfetch/releases/tag/v1.2.3",
    "assets": [
        {
            "name": "xfetch-1.2.3-x86_64-unknown-linux-gnu.tar.gz",
            "browser_download_url": "https://example.com/xfetch.tar.gz",
            "size": 1234
        },
        {
            "name": "xfetch-1.2.3-x86_64-pc-windows-msvc.zip",
            "browser_download_url": "https://example.com/xfetch.zip",
            "size": 2345
        },
        {
            "name": "SHA256SUMS",
            "browser_download_url": "https://example.com/SHA256SUMS",
            "size": 42
        },
        {
            "name": "SHA256SUMS.bundle",
            "browser_download_url": "https://example.com/SHA256SUMS.bundle",
            "size": 2048
        }
    ]
}"#;

// Parses release and assets.
#[test]
fn parses_release_and_assets() {
    let release = parse_release(FIXTURE).expect("parse");
    assert_eq!(release.version, Version::parse("1.2.3").expect("version"));
    assert_eq!(release.tag, "v1.2.3");
    assert_eq!(release.assets.len(), 4);

    let asset = choose_asset(&release, "x86_64-unknown-linux-gnu").expect("asset");
    assert_eq!(asset.url, "https://example.com/xfetch.tar.gz");

    let windows = choose_asset(&release, "x86_64-pc-windows-msvc").expect("windows asset");
    assert_eq!(windows.url, "https://example.com/xfetch.zip");

    assert!(
        choose_asset(&release, "aarch64-apple-darwin").is_none(),
        "missing targets must not match"
    );
    assert!(checksums_asset(&release).is_some());
    assert!(signature_asset(&release).is_some());
}

// Asset names use zip for windows.
#[test]
fn asset_names_use_zip_for_windows() {
    let version = Version::parse("1.2.3").expect("version");
    assert_eq!(
        asset_name(&version, "x86_64-unknown-linux-gnu"),
        "xfetch-1.2.3-x86_64-unknown-linux-gnu.tar.gz"
    );
    assert_eq!(
        asset_name(&version, "x86_64-pc-windows-msvc"),
        "xfetch-1.2.3-x86_64-pc-windows-msvc.zip"
    );
}

// Rejects bad tags.
#[test]
fn rejects_bad_tags() {
    let body = r#"{"tag_name": "not-a-version", "assets": []}"#;
    assert!(parse_release(body).is_err());
}

// Parses checksums with star suffix.
#[test]
fn parses_checksums_with_star_suffix() {
    let hash_a = "a".repeat(64);
    let hash_b = "b".repeat(64);
    let sums = format!(
        "{hash_a}  xfetch-1.2.3-x86_64-unknown-linux-gnu.tar.gz\n\
         {hash_b} *xfetch-1.2.3-aarch64-apple-darwin.tar.gz\n"
    );
    assert_eq!(
        parse_checksum(&sums, "xfetch-1.2.3-x86_64-unknown-linux-gnu.tar.gz"),
        Some(hash_a)
    );
    assert_eq!(
        parse_checksum(&sums, "xfetch-1.2.3-aarch64-apple-darwin.tar.gz"),
        Some(hash_b)
    );
    assert_eq!(parse_checksum(&sums, "other.tar.gz"), None);
}
