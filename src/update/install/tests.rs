#[cfg(unix)]
use super::*;
use crate::hash::sha256_hex;
#[cfg(unix)]
use crate::update::github::{self, Client};
use crate::update::platform;
#[cfg(unix)]
use std::fs;

// Sha256 matches known vector.
#[test]
fn sha256_matches_known_vector() {
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

// Release target is known on supported platforms.
#[test]
fn release_target_is_known_on_supported_platforms() {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    assert!(platform::release_target().is_some());
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    assert!(platform::release_target().is_none());
}

// Reads bounded rejects oversized payloads.
#[test]
fn reads_bounded_rejects_oversized_payloads() {
    use std::io::Read;

    fn read_bounded(reader: impl Read, cap: usize) -> Result<Vec<u8>, String> {
        let mut body = Vec::new();
        reader
            .take(cap as u64 + 1)
            .read_to_end(&mut body)
            .map_err(|err| format!("Read failed: {}", err))?;
        if body.len() > cap {
            return Err("Payload exceeds the size limit".to_string());
        }
        Ok(body)
    }

    let mut small = &b"abcd"[..];
    assert_eq!(read_bounded(&mut small, 8).expect("small"), b"abcd");
    let mut big = &b"abcdef"[..];
    assert!(read_bounded(&mut big, 3).is_err());
}

/// Full path against a real GitHub release: fetch, download, verify the
/// checksum, extract and replace. Ignored by default so offline builds and
/// CI do not depend on the network. Unix-only because running it on
/// Windows would replace the test harness itself.
#[cfg(unix)]
// Downloads verifies and runs the latest release.
#[test]
#[ignore = "requires network access"]
fn downloads_verifies_and_runs_the_latest_release() {
    let client = Client::new().expect("client");
    let release =
        github::fetch_latest(&client, &super::super::api_base()).expect("fetch latest release");
    let dir =
        std::env::temp_dir().join(format!("xfetch-update-test-network-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create scratch");

    let installed = update_prebuilt(&client, &release, &dir).expect("update");
    assert_eq!(
        installed.file_name().and_then(|n| n.to_str()),
        Some("xfetch")
    );

    let output = std::process::Command::new(&installed)
        .arg("--version")
        .output()
        .expect("run installed binary");
    assert!(output.status.success(), "installed binary failed to run");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.to_ascii_lowercase().contains("xfetch"),
        "unexpected version output: {}",
        stdout
    );

    let _ = fs::remove_dir_all(&dir);
}
