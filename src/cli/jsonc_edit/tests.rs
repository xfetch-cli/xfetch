use super::*;

// Replaces a nested scalar and keeps comments.
#[test]
fn replaces_a_nested_scalar_and_keeps_comments() {
    let text = "{\n  // keep\n  \"colors\": {\n    \"cpu\": \"red\", // note\n    \"os\": \"cyan\"\n  }\n}\n";
    let path = parse_path("colors.cpu");
    let output = replace_value_preserving(text, &path, "\"green\"").unwrap();
    assert!(output.contains("// keep"));
    assert!(output.contains("// note"));
    assert!(output.contains("\"cpu\": \"green\""));
}

// Replaces an array element.
#[test]
fn replaces_an_array_element() {
    let text = "{ \"modules\": [\"os\", \"cpu\", \"memory\"] }";
    let path = parse_path("modules.1");
    let output = replace_value_preserving(text, &path, "\"kernel\"").unwrap();
    assert_eq!(output, "{ \"modules\": [\"os\", \"kernel\", \"memory\"] }");
}

// Rejects missing paths.
#[test]
fn rejects_missing_paths() {
    let text = "{ \"colors\": { \"cpu\": \"red\" } }";
    assert!(replace_value_preserving(text, &parse_path("colors.gpu"), "\"blue\"").is_none());
}

// Handles escaped keys.
#[test]
fn handles_escaped_keys() {
    let text = "{ \"a\\\"b\": 1 }";
    let output = replace_value_preserving(text, &parse_path("a\"b"), "2").unwrap();
    assert_eq!(output, "{ \"a\\\"b\": 2 }");
}

// Same-length array replacement keeps comments inside the array.
#[test]
fn replaces_array_elements_and_keeps_inner_comments() {
    let text = "{ \"modules\": [\n  \"os\", // os note\n  \"cpu\" // cpu note\n] }";
    let path = parse_path("modules");
    let value = serde_json::json!(["cpu", "os"]);
    let output = replace_array_preserving(text, &path, &value).unwrap();
    assert!(output.contains("// os note"));
    assert!(output.contains("// cpu note"));
    let parsed = crate::config::parse_jsonc_str_strict(&output).unwrap();
    assert_eq!(parsed["modules"], serde_json::json!(["cpu", "os"]));
}

// Appending keeps the old tokens and trailing comments.
#[test]
fn appends_to_an_array_and_keeps_comments() {
    let text = "{ \"share_hide\": [\"hostname\" // note\n] }";
    let path = parse_path("share_hide");
    let value = serde_json::json!(["hostname", "user"]);
    let output = replace_array_preserving(text, &path, &value).unwrap();
    assert!(output.contains("// note"));
    let parsed = crate::config::parse_jsonc_str_strict(&output).unwrap();
    assert_eq!(
        parsed["share_hide"],
        serde_json::json!(["hostname", "user"])
    );
}

// Removing elements falls back to a token edit but keeps surrounding text.
#[test]
fn removes_from_an_array_and_keeps_outside_comments() {
    let text =
        "{\n  // before\n  \"share_hide\": [\"hostname\", \"user\"],\n  // after\n  \"x\": 1\n}";
    let path = parse_path("share_hide");
    let value = serde_json::json!(["hostname"]);
    let output = replace_array_preserving(text, &path, &value).unwrap();
    assert!(output.contains("// before"));
    assert!(output.contains("// after"));
    let parsed = crate::config::parse_jsonc_str_strict(&output).unwrap();
    assert_eq!(parsed["share_hide"], serde_json::json!(["hostname"]));
    assert_eq!(parsed["x"], serde_json::json!(1));
}

// Empty arrays can grow without losing their closing comments.
#[test]
fn appends_to_an_empty_array() {
    let text = "{ \"share_hide\": [ // empty\n] }";
    let path = parse_path("share_hide");
    let value = serde_json::json!(["user"]);
    let output = replace_array_preserving(text, &path, &value).unwrap();
    assert!(output.contains("// empty"));
    let parsed = crate::config::parse_jsonc_str_strict(&output).unwrap();
    assert_eq!(parsed["share_hide"], serde_json::json!(["user"]));
}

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
