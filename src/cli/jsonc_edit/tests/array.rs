use super::super::*;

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
