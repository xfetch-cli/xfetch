use super::super::*;
use std::fs;
use std::path::Path;

// Derives names and finds nested sources.
#[test]
fn derives_names_and_finds_nested_sources() {
    assert_eq!(
        name_from_wasm_file(
            Path::new("/tmp/xfetch-plugin-weather.wasm"),
            "xfetch-plugin-"
        ),
        Some("weather".to_string())
    );
    assert!(is_url("https://example.com/plugin.wasm"));
    assert!(has_path_separator("../x"));
    assert!(!has_path_separator("weather"));

    let root = temp_work_dir("xfetch-test-", "layout").expect("temp dir");
    let nested = root.join("plugins").join("plugins").join("weather");
    fs::create_dir_all(&nested).expect("nested dir");
    assert_eq!(
        find_remote_source_dir(&root, "weather", "plugins"),
        Some(nested)
    );
    fs::remove_dir_all(&root).expect("cleanup");
}

// Repo validation rejects options and empty values.
#[test]
fn repo_validation_rejects_options_and_empty_values() {
    assert!(validate_repo("https://github.com/xfetch-cli/plugins.git").is_ok());
    assert!(validate_repo("").is_err());
    assert!(validate_repo("--upload-pack=evil").is_err());
    assert!(validate_repo("-oProxyCommand=evil").is_err());
    assert!(validate_repo("https://example.com/a\0b").is_err());
}

// Reference validation rejects options, traversal and whitespace.
#[test]
fn reference_validation_rejects_options_and_whitespace() {
    for reference in ["main", "v0.2.0", "feature/x"] {
        assert!(
            validate_reference(reference).is_ok(),
            "rejected {:?}",
            reference
        );
    }
    for reference in [
        "",
        "--upload-pack=evil",
        "-x",
        "a..b",
        "a b",
        "a\\b",
        "a\0b",
    ] {
        assert!(
            validate_reference(reference).is_err(),
            "accepted {:?}",
            reference
        );
    }
}
