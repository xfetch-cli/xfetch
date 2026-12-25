use super::*;

// Appending to an array keeps the existing tokens and comments.
#[test]
fn save_appending_to_an_array_keeps_comments() {
    let dir = std::env::temp_dir().join(format!("xfetch-tui-array-append-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.jsonc");
    fs::write(
        &path,
        "{\n  \"share_hide\": [\n    \"hostname\" // hide note\n  ]\n}\n",
    )
    .unwrap();
    save(
        &path,
        &[],
        None,
        Some(&["hostname".to_string(), "user".to_string()]),
    )
    .expect("save");
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("// hide note"));
    let parsed = parse_jsonc_str_strict(&text).unwrap();
    assert_eq!(
        parsed["share_hide"],
        serde_json::json!(["hostname", "user"])
    );
    let _ = fs::remove_dir_all(&dir);
}

// Removing from an array may rewrite its inside, but comments outside survive.
#[test]
fn save_removing_from_an_array_keeps_outside_comments() {
    let dir = std::env::temp_dir().join(format!("xfetch-tui-array-remove-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.jsonc");
    fs::write(
        &path,
        "{\n  // before array\n  \"modules\": [\"os\", \"cpu\"],\n  // after array\n  \"future\": true\n}\n",
    )
    .unwrap();
    save(
        &path,
        &[],
        Some(&[ModuleConfig::Simple("os".to_string())]),
        None,
    )
    .expect("save");
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("// before array"));
    assert!(text.contains("// after array"));
    let parsed = parse_jsonc_str_strict(&text).unwrap();
    assert_eq!(parsed["modules"], serde_json::json!(["os"]));
    assert_eq!(parsed["future"], serde_json::json!(true));
    let _ = fs::remove_dir_all(&dir);
}
