use serde_json::json;

use super::super::provider::parse_manifest_value;

#[test]
fn provider_manifest_parses_guest_runtime_and_matches_magic() {
    let manifest = json!({
        "name": "wasm",
        "guest_runtime": {
            "id": "wasm",
            "protocol": 1,
            "extensions": ["wasm", ".Wasm"],
            "magic_hex": "0061736D",
        }
    });
    let provider = parse_manifest_value(&manifest, "fallback").expect("provider");
    assert_eq!(provider.layer, "wasm");
    assert_eq!(provider.id, "wasm");
    assert_eq!(provider.extensions, vec!["wasm".to_string()]);
    assert_eq!(provider.magic, vec![0x00, 0x61, 0x73, 0x6d]);
    assert!(provider.handles_magic(b"\0asm\x01\0\0\0"));
    assert!(provider.handles_magic(&[0x00, 0x61, 0x73, 0x6d]));
    assert!(!provider.handles_magic(b"\0as"));
    assert!(!provider.handles_magic(b"not wasm"));
    assert!(provider.handles_extension("WASM"));
    assert!(!provider.handles_extension("bin"));
}

#[test]
fn malformed_or_incompatible_guest_runtime_is_ignored() {
    let cases = [
        json!({"name": "plain"}),
        json!({"name": "wasm", "guest_runtime": {"id": "wasm", "protocol": 2, "magic_hex": "00"}}),
        json!({"name": "wasm", "guest_runtime": {"protocol": 1, "magic_hex": "00"}}),
        json!({"name": "wasm", "guest_runtime": {"id": "wasm", "protocol": 1, "magic_hex": "zz"}}),
        json!({"name": "wasm", "guest_runtime": {"id": "wasm", "protocol": 1, "extensions": "wasm"}}),
    ];
    for manifest in cases {
        assert!(
            parse_manifest_value(&manifest, "wasm").is_none(),
            "{manifest}"
        );
    }
}

#[test]
fn manifest_name_falls_back_and_empty_magic_never_matches() {
    let manifest = json!({
        "guest_runtime": {"id": "alt", "protocol": 1, "extensions": [], "magic_hex": "aa"}
    });
    let provider = parse_manifest_value(&manifest, "fallback").expect("provider");
    assert_eq!(provider.layer, "fallback");
    assert_eq!(provider.extensions, Vec::<String>::new());
    assert_eq!(provider.magic, vec![0xaa]);

    let no_magic = json!({"name": "alt", "guest_runtime": {"id": "alt", "protocol": 1}});
    let provider = parse_manifest_value(&no_magic, "fallback").expect("provider");
    assert!(provider.magic.is_empty());
    assert!(!provider.handles_magic(b"\0asm"));
}
