use super::*;

// Native install with sha256 is rejected.
#[test]
fn native_install_with_sha256_is_rejected() {
    let dir =
        std::env::temp_dir().join(format!("xfetch-plugin-native-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create native plugin dir");
    fs::write(dir.join("Cargo.toml"), "[package]\nname = \"native-test\"")
        .expect("write Cargo.toml");

    let err = build_and_install_plugin(&dir, "native-test", Some(&"a".repeat(64)))
        .expect_err("native install must reject --sha256");
    assert!(
        err.contains("not a WebAssembly artifact"),
        "unexpected error: {}",
        err
    );

    let _ = fs::remove_dir_all(&dir);
}

// Direct url with unsafe guest name is rejected.
#[test]
fn direct_url_with_unsafe_guest_name_is_rejected() {
    let err = install_plugin("https://example.com/bad%2Fname.wasm", None, None, None)
        .expect_err("unsafe URL-derived name must be rejected");
    assert!(
        err.contains("Invalid plugin name") && err.contains("derived from URL"),
        "unexpected error: {}",
        err
    );
}

// Direct url with normal guest name reaches the installer.
#[test]
fn direct_url_with_normal_guest_name_reaches_the_installer() {
    // The invalid digest fails inside the downloader before any network
    // access, proving the URL-derived "xfetch-plugin-weather" name passed
    // validation.
    let err = install_plugin(
        "https://example.com/xfetch-plugin-weather.wasm",
        None,
        Some("abc"),
        None,
    )
    .expect_err("invalid digest must be rejected");
    assert!(
        err.contains("guest runtime layer") && err.contains("xfetch install wasm"),
        "unexpected error: {}",
        err
    );
}
