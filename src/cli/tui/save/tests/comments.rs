use super::*;

// Save preserves comments and writes arrays.
#[test]
fn save_preserves_comments_and_writes_arrays() {
    let dir = std::env::temp_dir().join(format!("xfetch-tui-save-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.jsonc");
    fs::write(
        &path,
        "{\n  // keep\n  \"layout\": \"section\",\n  \"modules\": [\"os\"]\n}\n",
    )
    .unwrap();

    save(
        &path,
        &[
            ("layout", serde_json::json!("tree")),
            ("show_keys", serde_json::json!(true)),
            ("theme", serde_json::json!("nord")),
        ],
        Some(&[ModuleConfig::Simple("os".to_string())]),
        Some(&["hostname".to_string()]),
    )
    .expect("save");

    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("// keep"));
    let parsed = parse_jsonc_str_strict(&text).unwrap();
    assert_eq!(parsed["layout"], serde_json::json!("tree"));
    assert_eq!(parsed["show_keys"], serde_json::json!(true));
    assert_eq!(parsed["theme"], serde_json::json!("nord"));
    assert_eq!(parsed["share_hide"], serde_json::json!(["hostname"]));
    assert_eq!(parsed["modules"], serde_json::json!(["os"]));
    let _ = fs::remove_dir_all(&dir);
}

// Same-length array edits preserve comments inside the array.
#[test]
fn save_preserves_comments_inside_changed_arrays() {
    let dir =
        std::env::temp_dir().join(format!("xfetch-tui-array-comments-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.jsonc");
    fs::write(
        &path,
        "{\n  // top\n  \"modules\": [\n    \"os\", // os note\n    \"cpu\" // cpu note\n  ],\n  \"share_hide\": [\n    \"hostname\" // hide note\n  ]\n}\n",
    )
    .unwrap();
    save(
        &path,
        &[],
        Some(&[
            ModuleConfig::Simple("cpu".to_string()),
            ModuleConfig::Simple("os".to_string()),
        ]),
        Some(&["user".to_string()]),
    )
    .expect("save");
    let text = fs::read_to_string(&path).unwrap();
    for comment in ["// top", "// os note", "// cpu note", "// hide note"] {
        assert!(text.contains(comment), "missing {comment} in {text}");
    }
    let parsed = parse_jsonc_str_strict(&text).unwrap();
    assert_eq!(parsed["modules"], serde_json::json!(["cpu", "os"]));
    assert_eq!(parsed["share_hide"], serde_json::json!(["user"]));
    let _ = fs::remove_dir_all(&dir);
}
