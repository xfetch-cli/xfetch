use super::*;

// Manifest defaults are conservative.
#[test]
fn manifest_defaults_are_conservative() {
    let manifest = Manifest::default();
    assert_eq!(manifest.entry, "run");
    assert!(manifest.capabilities.http.allow.is_empty());
    assert!(manifest.capabilities.exec.allow.is_empty());
    assert!(manifest.capabilities.fs.is_empty());
    assert!(!manifest.capabilities.args);
    assert_eq!(manifest.limits.timeout_ms, 30_000);
}

// Parses full manifest.
#[test]
fn parses_full_manifest() {
    let json = r#"{
        "manifest_version": 1,
        "name": "weather-wasm",
        "kind": "info_provider",
        "runtime": "core",
        "capabilities": {
            "http": { "allow": ["https://wttr.in/*"] },
            "exec": { "allow": ["curl"], "env": ["PATH"] },
            "fs": [
                "~/.config/xfetch",
                { "host": "~/.cache/xfetch", "guest": "/data", "mode": "rw" }
            ],
            "env": ["HOME"]
        },
        "limits": { "timeout_ms": 5000, "memory_mb": 64 }
    }"#;

    let manifest: Manifest = serde_json::from_str(json).expect("parse manifest");

    assert_eq!(manifest.name.as_deref(), Some("weather-wasm"));
    assert_eq!(manifest.capabilities.http.allow.len(), 1);
    assert_eq!(manifest.capabilities.exec.allow, vec!["curl"]);
    match &manifest.capabilities.fs[1] {
        FsEntry::Mount { guest, mode, .. } => {
            assert_eq!(guest, "/data");
            assert_eq!(*mode, FsMode::Rw);
        }
        other => panic!("expected mount, got {:?}", other),
    }
    assert_eq!(manifest.limits.timeout_ms, 5000);
    assert_eq!(manifest.limits.memory_bytes(), 64 * 1024 * 1024);
}

// Parses sha256 and defaults to none.
#[test]
fn parses_sha256_and_defaults_to_none() {
    let with_hash = r#"{
        "sha256": "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD"
    }"#;
    let manifest: Manifest = serde_json::from_str(with_hash).expect("parse sha256");
    assert_eq!(
        manifest.sha256.as_deref(),
        Some("BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD")
    );

    let without_hash: Manifest = serde_json::from_str(r#"{ "name": "legacy" }"#).expect("parse");
    assert!(without_hash.sha256.is_none());
    assert!(Manifest::default().sha256.is_none());
}

// Sha256 roundtrips through serialization.
#[test]
fn sha256_roundtrips_through_serialization() {
    let manifest = Manifest {
        sha256: Some("a".repeat(64)),
        ..Manifest::default()
    };
    let json = serde_json::to_string(&manifest).expect("serialize");
    let parsed: Manifest = serde_json::from_str(&json).expect("parse");
    assert_eq!(parsed.sha256, manifest.sha256);
}

// Sidecar path replaces wasm extension.
#[test]
fn sidecar_path_replaces_wasm_extension() {
    let path = Path::new("/plugins/xfetch-plugin-weather.wasm");
    assert_eq!(
        sidecar_path(path),
        Some(PathBuf::from("/plugins/xfetch-plugin-weather.json"))
    );
}

// Reads embedded custom section.
#[test]
fn reads_embedded_custom_section() {
    let payload = br#"{"name":"embedded"}"#;
    let mut wasm = b"\0asm\x01\0\0\0".to_vec();
    wasm.push(0);
    let mut section = Vec::new();
    section.push(MANIFEST_SECTION.len() as u8);
    section.extend_from_slice(MANIFEST_SECTION.as_bytes());
    section.extend_from_slice(payload);
    wasm.push(section.len() as u8);
    wasm.extend_from_slice(&section);

    let found = read_custom_section(&wasm, MANIFEST_SECTION).expect("section");
    assert_eq!(found, payload);
    assert!(read_custom_section(&wasm, "other").is_none());
}

// Malformed section is ignored.
#[test]
fn malformed_section_is_ignored() {
    let wasm = b"\0asm\x01\0\0\0\x00\xff".to_vec();
    assert!(read_custom_section(&wasm, MANIFEST_SECTION).is_none());
}

// Normalize restores zeroed limits.
#[test]
fn normalize_restores_zeroed_limits() {
    let json = r#"{ "limits": { "timeout_ms": 0, "memory_mb": 0 } }"#;
    let manifest: Manifest = serde_json::from_str(json).expect("parse");
    let manifest = normalize(manifest);
    assert_eq!(manifest.limits.timeout_ms, 30_000);
    assert_eq!(manifest.limits.memory_mb, 256);
}
