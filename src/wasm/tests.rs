use super::*;

/// The WIT package is canonical in the api repository; the core keeps a
/// vendored copy for standalone builds. In a multi-repo checkout this test
/// fails when the copies drift.
// Vendored wit matches the api repository.
#[test]
fn vendored_wit_matches_the_api_repository() {
    let canonical_path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../api/wit/xfetch-runtime.wit");
    if !canonical_path.is_file() {
        // Standalone checkout: nothing to compare against.
        return;
    }

    let canonical = std::fs::read_to_string(&canonical_path).expect("read canonical WIT");
    assert_eq!(
        WIT, canonical,
        "wit/xfetch-runtime.wit drifted from api/wit/xfetch-runtime.wit; run `cp` to sync"
    );
}
