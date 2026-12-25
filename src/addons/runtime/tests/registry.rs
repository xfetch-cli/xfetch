use super::super::provider::{layer_from_manifest_filename, path_extension};

#[test]
fn layer_manifest_filenames_skip_install_and_backup_files() {
    assert_eq!(
        layer_from_manifest_filename("xfetch-layer-wasm.json").as_deref(),
        Some("wasm")
    );
    assert_eq!(
        layer_from_manifest_filename("xfetch-layer-wasm.install.json"),
        None
    );
    assert_eq!(
        layer_from_manifest_filename("xfetch-layer-wasm.json.bak"),
        None
    );
    assert_eq!(
        layer_from_manifest_filename("xfetch-layer-wasm.bak.json"),
        None
    );
    assert_eq!(layer_from_manifest_filename("xfetch-layer-.json"), None);
    assert_eq!(layer_from_manifest_filename("wasm.json"), None);
}

#[test]
fn path_extension_ignores_query_fragment_and_directories() {
    assert_eq!(
        path_extension("https://example.com/a/foo.wasm?download=1#x").as_deref(),
        Some("wasm")
    );
    assert_eq!(
        path_extension("https://example.com/a/FOO.WASM").as_deref(),
        Some("wasm")
    );
    assert_eq!(path_extension("https://example.com/a/file"), None);
    assert_eq!(path_extension("https://example.com/a.b/file"), None);
    assert_eq!(path_extension("https://example.com/a/file."), None);
}
