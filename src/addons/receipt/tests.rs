use std::fs;
use std::path::PathBuf;

use super::*;

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("xfetch-receipt-{}-{}", tag, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create scratch");
    dir
}

// Parses optional fields.
#[test]
fn parses_optional_fields() {
    let text = r#"{
      "schema_version": 1,
      "kind": "plugin",
      "name": "weather",
      "runtime": "native",
      "source": "catalog",
      "repo": "https://github.com/xfetch-cli/plugins.git",
      "path": "plugins/weather",
      "ref": "v0.2.0",
      "version": "0.2.0",
      "sdk_version": "0.3.0",
      "installed_at": 100,
      "sha256": "abc"
    }"#;
    let receipt: InstallReceipt = serde_json::from_str(text).expect("parse");
    assert_eq!(receipt.name, "weather");
    assert_eq!(receipt.reference.as_deref(), Some("v0.2.0"));
    assert_eq!(receipt.sdk_version.as_deref(), Some("0.3.0"));
    assert_eq!(receipt.method, None);
}

// Writes and reads a receipt.
#[test]
fn writes_and_reads_a_receipt() {
    let dir = scratch("roundtrip");
    let path = dir.join("install.json");
    let receipt = InstallReceipt {
        schema_version: SCHEMA_VERSION,
        kind: "effect".to_string(),
        name: "decrypt".to_string(),
        runtime: "native".to_string(),
        version: Some("0.2.0".to_string()),
        sdk_version: None,
        source: "local".to_string(),
        method: Some(InstallMethod::Source),
        repo: None,
        path: Some("/tmp/effects/decrypt".to_string()),
        reference: None,
        installed_at: 1,
        sha256: None,
    };
    receipt.write_to(&path).expect("write");
    assert_eq!(InstallReceipt::load_from(&path), Some(receipt));
    let _ = fs::remove_dir_all(&dir);
}

// Parses the optional install method.
#[test]
fn parses_install_method() {
    let text = r#"{
      "schema_version": 1,
      "kind": "plugin",
      "name": "gauges",
      "runtime": "native",
      "source": "catalog",
      "method": "prebuilt"
    }"#;
    let receipt: InstallReceipt = serde_json::from_str(text).expect("parse");
    assert_eq!(receipt.method, Some(InstallMethod::Prebuilt));
    let json = serde_json::to_value(&receipt).expect("serialize");
    assert_eq!(json["method"], "prebuilt");
}

// Rejects other schema versions.
#[test]
fn rejects_other_schema_versions() {
    let dir = scratch("schema");
    let path = dir.join("install.json");
    fs::write(
        &path,
        r#"{"schema_version":2,"kind":"plugin","name":"x","runtime":"native","source":"local"}"#,
    )
    .expect("write");
    assert!(InstallReceipt::load_from(&path).is_none());
    let _ = fs::remove_dir_all(&dir);
}
