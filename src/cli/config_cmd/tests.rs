use super::*;

// Lookup supports dotted paths and indices.
#[test]
fn lookup_supports_dotted_paths_and_indices() {
    let value = serde_json::json!({"colors": {"cpu": "red"}, "modules": ["os", "cpu"]});
    assert_eq!(
        lookup(&value, "colors.cpu"),
        Some(&Value::String("red".to_string()))
    );
    assert_eq!(
        lookup(&value, "modules.1"),
        Some(&Value::String("cpu".to_string()))
    );
    assert_eq!(lookup(&value, "modules.9"), None);
    assert_eq!(lookup(&value, "missing"), None);
}

// Set top level string preserves comments.
#[test]
fn set_top_level_string_preserves_comments() {
    let content = "{\n  // keep me\n  \"layout\": \"section\",\n  \"theme\": \"nord\"\n}\n";
    let updated = set_top_level_string(content, "layout", "right").unwrap();
    assert!(updated.contains("// keep me"));
    assert!(updated.contains("\"layout\": \"right\""));
    assert!(updated.contains("\"theme\": \"nord\""));
}

// Set top level string inserts a missing key.
#[test]
fn set_top_level_string_inserts_a_missing_key() {
    let content = "{\n  \"theme\": \"nord\"\n}\n";
    let updated = set_top_level_string(content, "layout", "right").unwrap();
    assert!(updated.contains("\"layout\": \"right\""));
    assert!(updated.contains("\"theme\": \"nord\""));
}

// Set top level string handles an empty object.
#[test]
fn set_top_level_string_handles_an_empty_object() {
    let updated = set_top_level_string("{\n}\n", "layout", "right").unwrap();
    let parsed = crate::config::parse_jsonc_str_strict(&updated).expect("valid jsonc");
    assert_eq!(parsed["layout"], "right");
}
