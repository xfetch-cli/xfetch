use std::fs;
use std::path::PathBuf;

use super::install::repo_root_layer_source;
use super::{layer_binary_name, layer_manifest_name, layer_wasm_name};

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-layer-test-{}-{}-{}",
        tag,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn repo_root_is_a_layer_when_the_manifest_name_matches() {
    let dir = temp_dir("root-matching");
    fs::write(
        dir.join("xfetch-layer.json"),
        r#"{"manifest_version":1,"name":"dev","kind":"layer","runtime":"native"}"#,
    )
    .unwrap();
    assert_eq!(repo_root_layer_source(&dir, "dev"), Some(dir.clone()));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn repo_root_is_not_a_layer_when_the_manifest_name_differs() {
    let dir = temp_dir("root-mismatch");
    fs::write(
        dir.join("xfetch-layer.json"),
        r#"{"manifest_version":1,"name":"other","kind":"layer","runtime":"native"}"#,
    )
    .unwrap();
    assert_eq!(repo_root_layer_source(&dir, "dev"), None);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn cargo_repo_root_is_a_native_layer_without_a_manifest() {
    let dir = temp_dir("root-cargo");
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"xfetch-layer-dev\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    assert_eq!(repo_root_layer_source(&dir, "dev"), Some(dir.clone()));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn wasm_and_manifest_names_never_gain_the_native_suffix() {
    assert_eq!(layer_wasm_name("demo"), "xfetch-layer-demo.wasm");
    assert_eq!(layer_manifest_name("demo"), "xfetch-layer-demo.json");
}

#[test]
fn native_binary_uses_the_platform_suffix() {
    let name = layer_binary_name("demo");
    if cfg!(target_os = "windows") {
        assert_eq!(name, "xfetch-layer-demo.exe");
    } else {
        assert_eq!(name, "xfetch-layer-demo");
    }
}
