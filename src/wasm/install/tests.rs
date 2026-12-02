use super::*;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

const MINIMAL_WASM: &[u8] = b"\0asm\x01\0\0\0";

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-wasm-install-test-{}-{}",
        tag,
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

// Name from url strips extension and query.
#[test]
fn name_from_url_strips_extension_and_query() {
    assert_eq!(
        name_from_path("https://example.com/releases/foo.wasm?download=1"),
        Some("foo".to_string())
    );
    assert_eq!(
        name_from_path("/tmp/xfetch-plugin-bar.wasm"),
        Some("xfetch-plugin-bar".to_string())
    );
}

// Plan detects artifact url.
#[test]
fn plan_detects_artifact_url() {
    let dir = temp_dir("url");
    fs::write(
        dir.join("xfetch-plugin.json"),
        r#"{ "artifact_url": "https://example.com/foo.wasm" }"#,
    )
    .expect("write manifest");

    match plan(&dir, "plugin", "foo").expect("plan") {
        SourceAction::Download { url, .. } => {
            assert_eq!(url, "https://example.com/foo.wasm");
        }
        other => panic!("expected download, got {:?}", other),
    }
}

// Plan falls back to native without hints.
#[test]
fn plan_falls_back_to_native_without_hints() {
    let dir = temp_dir("native");
    fs::write(dir.join("Cargo.toml"), "[package]\nname = \"foo\"").expect("write cargo");
    assert!(matches!(
        plan(&dir, "plugin", "foo").expect("plan"),
        SourceAction::NotWasm
    ));
}

// Plan requires artifact when manifest declares wasm.
#[test]
fn plan_requires_artifact_when_manifest_declares_wasm() {
    let dir = temp_dir("missing");
    fs::write(dir.join("xfetch-plugin.json"), r#"{ "runtime": "core" }"#).expect("write manifest");
    assert!(plan(&dir, "plugin", "foo").is_err());
}

// Plan ignores unrelated json sidecar.
#[test]
fn plan_ignores_unrelated_json_sidecar() {
    let dir = temp_dir("sidecar");
    fs::write(dir.join("foo.json"), r#"{ "unrelated": true }"#).expect("write json");
    // A JSON file named after the guest parses as a manifest but has no
    // wasm hints; the source is not wasm-only, so the native path wins.
    assert!(matches!(
        plan(&dir, "plugin", "foo").expect("plan"),
        SourceAction::NotWasm
    ));
}

// Local artifact with matching sha256 installs.
#[test]
fn local_artifact_with_matching_sha256_installs() {
    let dir = temp_dir("local-ok");
    let dest = dir.join("plugins");
    let artifact = dir.join("xfetch-plugin-sample.wasm");
    fs::write(&artifact, MINIMAL_WASM).expect("write wasm");
    let hash = crate::hash::sha256_hex(MINIMAL_WASM);

    install_file(
        &artifact,
        Some(&hash),
        &dest,
        "xfetch-plugin-",
        "sample",
        "plugin",
    )
    .expect("install verified artifact");

    assert_eq!(
        fs::read(dest.join("xfetch-plugin-sample.wasm")).expect("read installed"),
        MINIMAL_WASM
    );
}

// Local artifact with wrong sha256 is not installed.
#[test]
fn local_artifact_with_wrong_sha256_is_not_installed() {
    let dir = temp_dir("local-bad");
    let dest = dir.join("plugins");
    let artifact = dir.join("xfetch-plugin-sample.wasm");
    fs::write(&artifact, MINIMAL_WASM).expect("write wasm");
    let wrong = "0".repeat(64);

    let err = install_file(
        &artifact,
        Some(&wrong),
        &dest,
        "xfetch-plugin-",
        "sample",
        "plugin",
    )
    .expect_err("wrong digest must be rejected");

    assert!(
        err.contains("SHA-256 mismatch"),
        "unexpected error: {}",
        err
    );
    assert!(!dest.join("xfetch-plugin-sample.wasm").exists());
}

// Checked in artifact is verified instead of falling back to url.
#[test]
fn checked_in_artifact_is_verified_instead_of_falling_back_to_url() {
    let dir = temp_dir("checked-in");
    let dest = dir.join("plugins");
    fs::write(dir.join("chosen.wasm"), MINIMAL_WASM).expect("write wasm");
    fs::write(
        dir.join("xfetch-plugin.json"),
        r#"{
            "artifact": "chosen.wasm",
            "artifact_url": "http://127.0.0.1:9/should-not-be-used.wasm"
        }"#,
    )
    .expect("write manifest");

    let plan = match plan(&dir, "plugin", "sample").expect("plan") {
        SourceAction::Install(plan) => plan,
        other => panic!("expected checked-in artifact, got {:?}", other),
    };
    // The digest belongs to some other artifact: fail instead of silently
    // downloading the artifact_url alternative.
    let err = install(
        plan,
        Some(&"a".repeat(64)),
        &dest,
        "xfetch-plugin-",
        "sample",
        "plugin",
    )
    .expect_err("wrong checked-in digest must be rejected");

    assert!(
        err.contains("SHA-256 mismatch"),
        "unexpected error: {}",
        err
    );
    assert!(!dest.join("xfetch-plugin-sample.wasm").exists());
}

fn serve_once(body: Vec<u8>) -> (String, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind test server");
    let addr = listener.local_addr().expect("test server address");
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept request");
        let mut request = [0u8; 2048];
        let _ = stream.read(&mut request);
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: application/wasm\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        )
        .expect("write headers");
        stream.write_all(&body).expect("write body");
        stream.flush().expect("flush response");
    });
    (format!("http://{}/plugin.wasm", addr), handle)
}

// Download without sha256 is refused before the request.
#[test]
fn download_without_sha256_is_refused_before_the_request() {
    let dir = temp_dir("download-unverified");
    let dest = dir.join("plugins");
    let err = download_and_install(
        "http://127.0.0.1:9/plugin.wasm",
        None,
        None,
        &dest,
        "xfetch-plugin-",
        "remote",
        "plugin",
    )
    .expect_err("unverified downloads must be rejected");
    assert!(err.contains("SHA-256"), "unexpected error: {}", err);
    assert!(!dest.exists());
}

// Download with matching sha256 still installs.
#[test]
fn download_with_matching_sha256_still_installs() {
    let body = MINIMAL_WASM.to_vec();
    let (url, server) = serve_once(body.clone());
    let dir = temp_dir("download-ok");
    let dest = dir.join("plugins");
    let hash = crate::hash::sha256_hex(&body);

    download_and_install(
        &url,
        None,
        Some(&hash),
        &dest,
        "xfetch-plugin-",
        "remote",
        "plugin",
    )
    .expect("download and verify");
    server.join().expect("test server");

    assert_eq!(
        fs::read(dest.join("xfetch-plugin-remote.wasm")).expect("read installed"),
        body
    );
}
