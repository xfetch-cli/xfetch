use super::super::*;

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
