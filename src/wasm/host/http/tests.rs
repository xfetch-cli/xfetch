use super::*;
use crate::wasm::host::{HostContext, HostErrorKind};
use crate::wasm::manifest::Manifest;
use crate::wasm::policy::Policy;
use std::time::{Duration, Instant};

fn context(json: &str) -> HostContext {
    let manifest: Manifest = serde_json::from_str(json).expect("manifest");
    HostContext {
        policy: Policy::from_manifest(&manifest),
        deadline: Instant::now() + Duration::from_secs(5),
        name: "test".to_string(),
        kind: crate::wasm::GuestKind::Plugin,
    }
}

// Parse headers accepts object and pairs.
#[test]
fn parse_headers_accepts_object_and_pairs() {
    let object = parse_headers(Some(&json!({ "accept": "application/json" })));
    assert_eq!(
        object.expect("object"),
        vec![("accept".to_string(), "application/json".to_string())]
    );

    let pairs = parse_headers(Some(&json!([["set-cookie", "a"], ["set-cookie", "b"]])));
    assert_eq!(pairs.expect("pairs").len(), 2);
}

// Denied url fails before network.
#[test]
fn denied_url_fails_before_network() {
    let ctx = context("{}");
    let err = request(&json!({ "url": "https://example.com" }), &ctx).expect_err("denied");
    assert_eq!(err.kind, HostErrorKind::Denied);
}

// Allowed url but connection failure is reported.
#[test]
fn allowed_url_but_connection_failure_is_reported() {
    // Reserved TEST-NET-1 address: allowlisted on purpose, never routable.
    let ctx = context(r#"{ "capabilities": { "http": { "allow": ["http://192.0.2.1/*"] } } }"#);
    let err = request(
        &json!({ "url": "http://192.0.2.1/", "timeout_ms": 200 }),
        &ctx,
    )
    .expect_err("unreachable");
    assert!(matches!(
        err.kind,
        HostErrorKind::Failed | HostErrorKind::Timeout
    ));
}

// Successful request returns status headers and body.
#[test]
fn successful_request_returns_status_headers_and_body() {
    use std::io::{Read, Write};
    use std::net::TcpListener;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("addr").port();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut buf = [0u8; 1024];
        let _ = stream.read(&mut buf);
        stream
            .write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nContent-Type: text/plain\r\nX-Test: yes\r\n\r\nhello",
            )
            .expect("write");
    });

    let url = format!("http://127.0.0.1:{port}/");
    let allow = format!(r#"{{ "capabilities": {{ "http": {{ "allow": ["{url}"] }} }} }}"#);
    let ctx = context(&allow);
    let result = request(&json!({ "url": url, "timeout_ms": 2000 }), &ctx).expect("request");
    server.join().expect("server");

    assert_eq!(result["status"], 200);
    assert_eq!(result["body_base64"], "aGVsbG8=");
    assert!(result["headers"].as_array().is_some_and(|headers| {
        headers
            .iter()
            .any(|header| header[0] == "x-test" && header[1] == "yes")
    }));
}
