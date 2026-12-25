use serde_json::json;

use super::super::types::{DescribedArtifact, GuestKind};

#[test]
fn guest_kind_roundtrips_wire_names() {
    for (kind, name) in [
        (GuestKind::Plugin, "plugin"),
        (GuestKind::Effect, "effect"),
        (GuestKind::Extension, "extension"),
        (GuestKind::Command, "command"),
        (GuestKind::Layer, "layer"),
    ] {
        assert_eq!(kind.as_str(), name);
        assert_eq!(GuestKind::parse(name), Some(kind));
    }
    assert_eq!(GuestKind::parse("plugin "), None);
    assert_eq!(GuestKind::parse("unknown"), None);
}

#[test]
fn described_artifact_deserializes_provider_payload() {
    let value = json!({
        "handles": true,
        "runtime": "wasm",
        "manifest_source": "default",
        "info": {
            "name": "sample",
            "version": "1.2.3",
            "description": "Sample guest",
            "kind": "info_provider",
            "runtime_hint": "core",
            "timeout_ms": 5000,
            "capability_lines": ["HTTP allow: none"],
            "limits_line": "timeout 5000 ms"
        }
    });
    let described: DescribedArtifact = serde_json::from_value(value).expect("described");
    assert!(described.handles);
    assert_eq!(described.runtime, "wasm");
    assert_eq!(described.manifest_source.as_deref(), Some("default"));
    let info = described.info.expect("info");
    assert_eq!(info.name.as_deref(), Some("sample"));
    assert_eq!(info.version.as_deref(), Some("1.2.3"));
    assert_eq!(info.timeout_ms, 5000);
    assert_eq!(info.capability_lines, vec!["HTTP allow: none".to_string()]);
    assert_eq!(info.limits_line.as_deref(), Some("timeout 5000 ms"));

    let unhandled: DescribedArtifact = serde_json::from_value(json!({
        "handles": false, "runtime": "wasm", "manifest_source": null, "info": null
    }))
    .expect("unhandled");
    assert!(!unhandled.handles);
    assert!(unhandled.info.is_none());
}
