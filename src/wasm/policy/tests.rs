use super::*;
use crate::wasm::manifest::Manifest;

// Glob matches star patterns.
#[test]
fn glob_matches_star_patterns() {
    assert!(glob_match("https://wttr.in/*", "https://wttr.in/?format=3"));
    assert!(glob_match(
        "https://*.github.com/*",
        "https://api.github.com/users/x"
    ));
    assert!(!glob_match("https://wttr.in/*", "https://example.com/"));
    assert!(glob_match("*", "anything"));
    assert!(!glob_match("https://wttr.in/*", "http://wttr.in/"));
}

// Glob handles question mark and literals.
#[test]
fn glob_handles_question_mark_and_literals() {
    assert!(glob_match("file-?.txt", "file-a.txt"));
    assert!(!glob_match("file-?.txt", "file-ab.txt"));
    assert!(glob_match("curl", "curl"));
    assert!(!glob_match("curl", "curlx"));
}

// Empty policy denies everything.
#[test]
fn empty_policy_denies_everything() {
    let policy = Policy::from_manifest(&Manifest::default());
    assert!(!policy.http_allowed("https://example.com"));
    assert!(!policy.exec_allowed("curl"));
    assert!(!policy.env_allowed("HOME"));
    assert!(!policy.exec_env_allowed("PATH"));
    assert!(policy.fs_mounts().is_empty());
}

// Exec matches file name only.
#[test]
fn exec_matches_file_name_only() {
    let json = r#"{ "capabilities": { "exec": { "allow": ["curl"] } } }"#;
    let manifest: Manifest = serde_json::from_str(json).expect("parse");
    let policy = Policy::from_manifest(&manifest);
    assert!(policy.exec_allowed("curl"));
    assert!(policy.exec_allowed("/usr/bin/curl"));
    assert!(!policy.exec_allowed("docker"));
}

// String fs entry mounts read only at host path.
#[test]
fn string_fs_entry_mounts_read_only_at_host_path() {
    let json = r#"{ "capabilities": { "fs": ["/tmp"] } }"#;
    let manifest: Manifest = serde_json::from_str(json).expect("parse");
    let policy = Policy::from_manifest(&manifest);
    assert_eq!(policy.fs_mounts().len(), 1);
    assert_eq!(policy.fs_mounts()[0].guest, "/tmp");
    assert_eq!(policy.fs_mounts()[0].mode, FsMode::Ro);
}
