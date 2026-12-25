use super::*;
use std::fs;
use std::path::{Path, PathBuf};

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("xfetch-receipt-{}-{}", tag, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create scratch");
    dir
}

// Parses a prebuilt receipt.
#[test]
fn parses_a_prebuilt_receipt() {
    let text = r#"{
        "schema_version": 1,
        "method": "prebuilt",
        "path": "C:\\Users\\u\\AppData\\Local\\Programs\\xfetch\\bin\\xfetch.exe",
        "version": "1.0.3",
        "source": "install-prebuilt.ps1",
        "installed_at": "2026-11-05T10:00:00Z"
    }"#;
    let receipt: InstallReceipt = serde_json::from_str(text).expect("parse");
    assert_eq!(receipt.schema_version, 1);
    assert_eq!(receipt.method, Method::Prebuilt);
    assert!(receipt.source_path.is_none());
}

// Parses a source receipt.
#[test]
fn parses_a_source_receipt() {
    let text = r#"{
        "schema_version": 1,
        "method": "source",
        "path": "/home/u/.cargo/bin/xfetch",
        "source_path": "/home/u/repos/xfetch",
        "repo": "https://github.com/xfetch-cli/xfetch.git",
        "commit": "abc123"
    }"#;
    let receipt: InstallReceipt = serde_json::from_str(text).expect("parse");
    assert_eq!(receipt.method, Method::Source);
    assert_eq!(
        receipt.source_path.as_deref(),
        Some(Path::new("/home/u/repos/xfetch"))
    );
}

// Rejects unsupported schema versions.
#[test]
fn rejects_unsupported_schema_versions() {
    let dir = scratch("schema");
    let path = dir.join("install.json");
    fs::write(
        &path,
        r#"{"schema_version": 2, "method": "prebuilt", "path": "xfetch"}"#,
    )
    .expect("write");
    assert!(InstallReceipt::load_from(&path).is_none());
    let _ = fs::remove_dir_all(&dir);
}

// Matches the recorded executable.
#[test]
fn matches_the_recorded_executable() {
    let dir = scratch("match");
    let binary = dir.join("xfetch");
    fs::write(&binary, b"binary").expect("write");
    let text = format!(
        r#"{{"schema_version":1,"method":"prebuilt","path":"{}"}}"#,
        binary.to_string_lossy().replace('\\', "\\\\")
    );
    let receipt: InstallReceipt = serde_json::from_str(&text).expect("parse");
    assert!(receipt.matches_executable(&binary));
    assert!(!receipt.matches_executable(&dir.join("other")));
    let _ = fs::remove_dir_all(&dir);
}
