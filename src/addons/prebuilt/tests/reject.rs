use crate::addons::catalog::CatalogEntry;
use crate::addons::model::AddonKind;

use super::super::artifact::PrebuiltArtifact;
use super::super::install::install;

// Rejects path-like install names before any network access.
#[test]
fn install_rejects_path_like_names() {
    let entry = CatalogEntry {
        name: "x".to_string(),
        description: String::new(),
        version: None,
        kind: None,
        runtime: None,
        path: None,
        install: None,
        guest_runtime: None,
        capabilities: None,
        repo: None,
        reference: None,
        sdk_version: None,
        min_xfetch_version: None,
        category: None,
    };
    let artifact = PrebuiltArtifact::Native {
        url: "https://example.com/x".to_string(),
        sha256: "a".repeat(64),
        target: "x86_64-test".to_string(),
        manifest: None,
    };
    let err = install(AddonKind::Plugin, "../evil", &entry, &artifact, None)
        .expect_err("path-like names must be rejected");
    assert!(
        err.contains("Invalid guest name"),
        "unexpected error: {}",
        err
    );
}
