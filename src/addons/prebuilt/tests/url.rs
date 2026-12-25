use super::super::repo::{raw_base, repo_file_url, safe_repo_path};

// Derives raw URLs for canonical GitHub repositories.
#[test]
fn raw_base_handles_github_remotes() {
    assert_eq!(
        raw_base("https://github.com/xfetch-cli/plugins.git", "main").as_deref(),
        Some("https://raw.githubusercontent.com/xfetch-cli/plugins/main")
    );
    assert_eq!(
        raw_base("https://github.com/xfetch-cli/effects/", "dev").as_deref(),
        Some("https://raw.githubusercontent.com/xfetch-cli/effects/dev")
    );
    assert!(raw_base("https://gitlab.com/xfetch-cli/plugins.git", "main").is_none());
    assert!(raw_base("https://github.com/xfetch-cli/plugins.git", "..").is_none());
}

// Rejects catalog paths that could escape the repository.
#[test]
fn safe_paths_reject_traversal() {
    assert_eq!(
        safe_repo_path("/plugins/gauges/").unwrap(),
        "plugins/gauges".to_string()
    );
    assert!(safe_repo_path("../plugins/gauges").is_err());
    assert!(safe_repo_path("plugins/../../etc").is_err());
    assert!(safe_repo_path("").is_err());
    assert_eq!(safe_repo_path(".").unwrap(), "".to_string());
}

// Root-level catalog entries resolve artifact files at the repository root.
#[test]
fn root_path_builds_root_artifact_urls() {
    assert_eq!(
        repo_file_url(
            "https://raw.githubusercontent.com/o/r/main",
            "",
            "xfetch-artifacts.json"
        ),
        "https://raw.githubusercontent.com/o/r/main/xfetch-artifacts.json"
    );
    assert_eq!(
        repo_file_url(
            "https://raw.githubusercontent.com/o/r/main",
            "layers/x",
            "xfetch-layer.json"
        ),
        "https://raw.githubusercontent.com/o/r/main/layers/x/xfetch-layer.json"
    );
}
