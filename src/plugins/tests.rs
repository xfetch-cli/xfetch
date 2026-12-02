use super::*;
use std::path::Path;

#[cfg(unix)]
// Extract plugin name linux.
#[test]
fn test_extract_plugin_name_linux() {
    let path = Path::new("/usr/lib/xfetch/plugins/xfetch-plugin-hello");
    assert_eq!(extract_plugin_name(path), Some("hello".to_string()));
}

// Extract plugin name with exe.
#[test]
fn test_extract_plugin_name_with_exe() {
    let path = Path::new("xfetch-plugin-hello.exe");
    let result = extract_plugin_name(path);
    if cfg!(target_os = "windows") {
        assert_eq!(result, Some("hello".to_string()));
    } else {
        assert_eq!(result, Some("hello.exe".to_string()));
    }
}

// Extract plugin name no match.
#[test]
fn test_extract_plugin_name_no_match() {
    let path = Path::new("/usr/bin/something-else");
    assert_eq!(extract_plugin_name(path), None);
}

// Receipts and backups are not plugins.
#[test]
fn test_receipts_and_backups_are_not_plugins() {
    assert_eq!(
        extract_plugin_name(Path::new("xfetch-plugin-weather.install.json")),
        None
    );
    assert_eq!(
        extract_plugin_name(Path::new("xfetch-plugin-weather.bak")),
        None
    );
}

// Extract plugin name invalid utf8.
#[test]
fn test_extract_plugin_name_invalid_utf8() {
    let path = Path::new("/tmp/random-file");
    assert_eq!(extract_plugin_name(path), None);
}

// Plugin binary name.
#[test]
fn test_plugin_binary_name() {
    let name = plugin_binary_name("test");
    if cfg!(target_os = "windows") {
        assert_eq!(name, "xfetch-plugin-test.exe");
    } else {
        assert_eq!(name, "xfetch-plugin-test");
    }
}

// Candidate plugin dirs include sibling repo.
#[test]
fn test_candidate_plugin_dirs_include_sibling_repo() {
    let base = Path::new("/workspace/xfetch");
    let candidates = candidate_plugin_dirs_from(base, "animate-logo");

    assert!(candidates.contains(&PathBuf::from(
        "/workspace/xfetch/plugins/plugins/animate-logo"
    )));
}

// Candidate plugin dirs include parent sibling repo.
#[test]
fn test_candidate_plugin_dirs_include_parent_sibling_repo() {
    let base = Path::new("/workspace/xfetch/core");
    let candidates = candidate_plugin_dirs_from(base, "animate-logo");

    assert!(candidates.contains(&PathBuf::from(
        "/workspace/xfetch/plugins/plugins/animate-logo"
    )));
}

// Candidate binary paths include workspace target.
#[test]
fn test_candidate_binary_paths_include_workspace_target() {
    let plugin_dir = Path::new("/workspace/xfetch/plugins/plugins/animate-logo");
    let candidates = candidate_plugin_binary_paths_from(plugin_dir, "xfetch-plugin-animate-logo");

    assert!(candidates.contains(&PathBuf::from(
        "/workspace/xfetch/plugins/plugins/animate-logo/target/release/xfetch-plugin-animate-logo"
    )));
    assert!(candidates.contains(&PathBuf::from(
        "/workspace/xfetch/plugins/target/release/xfetch-plugin-animate-logo"
    )));
}
