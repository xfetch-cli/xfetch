use std::fs;
use std::path::PathBuf;

use super::native::find_sidecar_manifest;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("xfetch-layer-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn finds_sidecar_manifest_next_to_native_layer() {
    let dir = temp_dir("sidecar");
    let binary = dir.join("xfetch-layer-demo");
    fs::write(&binary, b"binary").expect("write binary");
    assert_eq!(find_sidecar_manifest(&binary), None);

    let layer_manifest = dir.join("xfetch-layer.json");
    fs::write(&layer_manifest, b"{}").expect("write manifest");
    assert_eq!(find_sidecar_manifest(&binary), Some(layer_manifest));

    let stem_manifest = dir.join("xfetch-layer-demo.json");
    fs::write(&stem_manifest, b"{}").expect("write stem manifest");
    assert_eq!(find_sidecar_manifest(&binary), Some(stem_manifest));
    let _ = fs::remove_dir_all(&dir);
}
