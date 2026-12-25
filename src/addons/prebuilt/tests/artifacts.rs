use super::super::index::NativeArtifacts;
use super::super::install::expected_sha;

// Parses the native artifact sidecar.
#[test]
fn parses_native_artifact_index() {
    let artifacts: NativeArtifacts = serde_json::from_str(
        r#"{
            "schema_version": 1,
            "artifacts": {
                "x86_64-unknown-linux-gnu": {
                    "url": "https://example.com/gauges",
                    "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
                }
            }
        }"#,
    )
    .unwrap();
    assert_eq!(artifacts.schema_version, 1);
    assert!(artifacts.artifacts.contains_key("x86_64-unknown-linux-gnu"));
}

// The explicit --sha256 value wins over the published digest.
#[test]
fn sha_override_takes_precedence() {
    let published = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let override_value = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    assert_eq!(
        expected_sha(Some(override_value), published).unwrap(),
        override_value
    );
    assert_eq!(expected_sha(None, published).unwrap(), published);
    assert!(expected_sha(Some("not-hex"), published).is_err());
}
