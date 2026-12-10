use super::*;

// Accepts plain guest names.
#[test]
fn accepts_plain_guest_names() {
    for name in ["weather", "wasm-matrix", "night_mode", "v1.2.3", "-leading"] {
        assert!(validate_guest_name(name).is_ok(), "rejected {}", name);
    }
}

// Rejects path traversal and separators.
#[test]
fn rejects_path_traversal_and_separators() {
    for name in [
        "", ".", "..", "../evil", "a/b", "a\\b", "a b", "a\0b", "café",
    ] {
        assert!(validate_guest_name(name).is_err(), "accepted {:?}", name);
    }
}

// Temp work dir is created under temp.
#[test]
fn temp_work_dir_is_created_under_temp() {
    let dir = temp_work_dir("xfetch-test-", "guest").expect("temp dir");
    assert!(dir.is_dir());
    assert!(dir.starts_with(std::env::temp_dir()));
    assert!(
        dir.file_name()
            .expect("name")
            .to_string_lossy()
            .contains("guest")
    );
    fs::remove_dir_all(&dir).expect("cleanup");
}

#[cfg(unix)]
// Temp work dir is owner only on unix.
#[test]
fn temp_work_dir_is_owner_only_on_unix() {
    use std::os::unix::fs::PermissionsExt;

    let dir = temp_work_dir("xfetch-test-", "guest-mode").expect("temp dir");
    let mode = fs::metadata(&dir).expect("metadata").permissions().mode();
    assert_eq!(
        mode & 0o077,
        0,
        "work dir must not be group/world-accessible"
    );
    assert_eq!(mode & 0o700, 0o700, "work dir must be owner-accessible");
    fs::remove_dir_all(&dir).expect("cleanup");
}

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

// Temp work dir rejects unsafe names.
#[test]
fn temp_work_dir_rejects_unsafe_names() {
    assert!(temp_work_dir("xfetch-test-", "../escape").is_err());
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
