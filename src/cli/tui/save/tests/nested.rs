use super::*;

// Nested custom_x updates create the object without dropping root comments.
#[test]
fn save_creates_nested_custom_x_paths() {
    let dir = std::env::temp_dir().join(format!("xfetch-tui-custom-x-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.jsonc");
    fs::write(
        &path,
        "{\n  // keep\n  \"layout\": \"custom-x\",\n  \"future\": true\n}\n",
    )
    .unwrap();
    save(
        &path,
        &[("custom_x.top", serde_json::json!("X{fill}"))],
        None,
        None,
    )
    .expect("save");
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("// keep"));
    let parsed = parse_jsonc_str_strict(&text).unwrap();
    assert_eq!(parsed["custom_x"]["top"], serde_json::json!("X{fill}"));
    assert_eq!(parsed["future"], serde_json::json!(true));
    let _ = fs::remove_dir_all(&dir);
}

// Adding a field under an existing object preserves comments and siblings.
#[test]
fn save_updates_existing_custom_x_without_losing_comments() {
    let dir = std::env::temp_dir().join(format!("xfetch-tui-custom-x2-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.jsonc");
    fs::write(
        &path,
        "{\n  // root note\n  \"custom_x\": {\n    \"top\": \"x\" // top note\n  },\n  \"future\": true\n}\n",
    )
    .unwrap();
    save(
        &path,
        &[("custom_x.bottom", serde_json::json!("y"))],
        None,
        None,
    )
    .expect("save");
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("// root note"));
    assert!(text.contains("// top note"));
    let parsed = parse_jsonc_str_strict(&text).unwrap();
    assert_eq!(parsed["custom_x"]["top"], serde_json::json!("x"));
    assert_eq!(parsed["custom_x"]["bottom"], serde_json::json!("y"));
    assert_eq!(parsed["future"], serde_json::json!(true));
    let _ = fs::remove_dir_all(&dir);
}
