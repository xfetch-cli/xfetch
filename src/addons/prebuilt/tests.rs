use super::*;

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

// Host target keys always start with the current target triple.
#[test]
fn host_target_keys_include_the_host_triple() {
    let keys = host_target_keys();
    let host = host_triple(std::env::consts::ARCH, std::env::consts::OS);
    assert_eq!(keys.first().map(String::as_str), Some(host.as_str()));
    assert!(!keys.is_empty());
}

// Recognizes the executable formats accepted by the native installer.
#[test]
fn detects_native_executables() {
    assert!(looks_like_executable(b"\x7fELF\x02\x01\x01"));
    assert!(looks_like_executable(b"MZ\x90\x00"));
    assert!(looks_like_executable(&[0xcf, 0xfa, 0xed, 0xfe, 0, 0, 0, 0]));
    assert!(looks_like_executable(&[0xca, 0xfe, 0xba, 0xbe, 0, 0, 0, 0]));
    assert!(!looks_like_executable(b"<!DOCTYPE html>"));
    assert!(!looks_like_executable(b""));
}

// Manifest kinds are checked against the command family.
#[test]
fn manifest_kinds_match_the_family() {
    let plugin = Manifest {
        kind: Some("info_provider".to_string()),
        ..Manifest::default()
    };
    assert!(manifest_matches(AddonKind::Plugin, &plugin));
    assert!(!manifest_matches(AddonKind::Effect, &plugin));

    let extension = Manifest {
        kind: Some("config_provider".to_string()),
        ..Manifest::default()
    };
    assert!(manifest_matches(AddonKind::Extension, &extension));

    let layer = Manifest {
        kind: Some("layer".to_string()),
        ..Manifest::default()
    };
    assert!(manifest_matches(AddonKind::Layer, &layer));
    assert!(!manifest_matches(AddonKind::Command, &layer));

    let no_kind = Manifest::default();
    assert!(manifest_matches(AddonKind::Command, &no_kind));
}

// Parses the native artifact sidecar.
#[test]
fn parses_native_artifact_index() {
    let artifacts: NativeArtifacts = serde_json::from_str(
        r#"{
            "schema_version": 1,
            "artifacts": {
                "x86_64-unknown-linux-gnu": {
                    "url": "https://example.com/gauges",
                    "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
                }
            }
        }"#,
    )
    .unwrap();
    assert_eq!(artifacts.schema_version, 1);
    assert!(artifacts.artifacts.contains_key("x86_64-unknown-linux-gnu"));
}

// The explicit --sha256 value wins over the published digest.
#[test]
fn sha_override_takes_precedence() {
    let published = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let override_value = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    assert_eq!(
        expected_sha(Some(override_value), published).unwrap(),
        override_value
    );
    assert_eq!(expected_sha(None, published).unwrap(), published);
    assert!(expected_sha(Some("not-hex"), published).is_err());
}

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
    };
    let err = install(AddonKind::Plugin, "../evil", &entry, &artifact, None)
        .expect_err("path-like names must be rejected");
    assert!(
        err.contains("Invalid guest name"),
        "unexpected error: {}",
        err
    );
}

// Downloads, verifies and installs a native executable, including the
// executable permission bit on Unix.
#[test]
fn installs_a_verified_native_artifact() {
    use std::io::{Read, Write};
    use std::net::TcpListener;

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let bytes = b"\x7fELF\x02\x01\x01\x00".to_vec();
    let expected = bytes.clone();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = [0u8; 1024];
        let _ = stream.read(&mut request);
        let header = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            expected.len()
        );
        stream.write_all(header.as_bytes()).unwrap();
        stream.write_all(&expected).unwrap();
    });

    let directory = std::env::temp_dir().join(format!(
        "xfetch-prebuilt-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let url = format!("http://{}/gauges", address);
    let sha = crate::hash::sha256_hex(&bytes);
    install_native(
        AddonKind::Plugin,
        "gauges",
        &url,
        &sha,
        "x86_64-test",
        &directory,
    )
    .unwrap();
    server.join().unwrap();

    let installed = directory.join(AddonKind::Plugin.binary_name("gauges"));
    assert_eq!(std::fs::read(&installed).unwrap(), bytes);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&installed).unwrap().permissions().mode();
        assert_ne!(mode & 0o111, 0);
    }
    let _ = std::fs::remove_dir_all(&directory);
}

// Parallel jobs run concurrently, keep catalog order and stay isolated.
#[test]
fn parallel_jobs_run_concurrently_and_preserve_order() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    let items = vec![0usize, 1, 2, 3, 4, 5];
    let active = AtomicUsize::new(0);
    let peak = AtomicUsize::new(0);
    let results = run_parallel_jobs(&items, 3, |_, &item| {
        let now = active.fetch_add(1, Ordering::SeqCst) + 1;
        peak.fetch_max(now, Ordering::SeqCst);
        std::thread::sleep(std::time::Duration::from_millis(25));
        active.fetch_sub(1, Ordering::SeqCst);
        if item == 2 {
            Err(format!("failed {}", item))
        } else {
            Ok(item * 10)
        }
    });

    assert!(peak.load(Ordering::SeqCst) >= 2, "jobs did not overlap");
    assert_eq!(
        results,
        vec![
            (0, Ok(0)),
            (1, Ok(10)),
            (2, Err("failed 2".to_string())),
            (3, Ok(30)),
            (4, Ok(40)),
            (5, Ok(50)),
        ]
    );
}

// Transient prebuilt failures are retried, deterministic ones are not.
#[test]
fn classifies_transient_prebuilt_errors() {
    assert!(is_transient_error(
        "Failed to fetch 'https://example.com': HTTP 503"
    ));
    assert!(is_transient_error(
        "Failed to download 'https://example.com': timeout"
    ));
    assert!(!is_transient_error(
        "Refusing to install native plugin 'x': SHA-256 mismatch"
    ));
    assert!(!is_transient_error(
        "Invalid manifest 'https://example.com/x.json'"
    ));
}
