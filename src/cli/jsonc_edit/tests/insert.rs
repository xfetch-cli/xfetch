use super::super::*;

// Missing object keys are inserted without rewriting the surrounding text.
#[test]
fn inserts_an_object_key_and_keeps_comments() {
    let text = "{\n  // note\n  \"custom_x\": {\n    \"top\": \"x\" // top note\n  }\n}";
    let value = "\"y\"";
    let output = insert_object_key_preserving(text, &parse_path("custom_x.bottom"), value).unwrap();
    assert!(output.contains("// note"));
    assert!(output.contains("// top note"));
    let parsed = crate::config::parse_jsonc_str_strict(&output).unwrap();
    assert_eq!(parsed["custom_x"]["bottom"], serde_json::json!("y"));
}
