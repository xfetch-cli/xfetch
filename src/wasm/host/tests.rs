use super::*;
use crate::wasm::GuestKind;
use crate::wasm::manifest::Manifest;
use crate::wasm::policy::Policy;
use serde_json::Value;

fn context() -> HostContext {
    HostContext {
        policy: Policy::from_manifest(&Manifest::default()),
        deadline: Instant::now() + Duration::from_secs(10),
        name: "test".to_string(),
        kind: GuestKind::Plugin,
    }
}

fn parse_response(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).expect("valid JSON response")
}

// Unknown op is unsupported.
#[test]
fn unknown_op_is_unsupported() {
    let response = parse_response(&dispatch("nope", b"{}", &context()));
    assert_eq!(response["ok"], Value::Bool(false));
    assert_eq!(response["error"]["kind"], "unsupported");
}

// Invalid args report failure.
#[test]
fn invalid_args_report_failure() {
    let response = parse_response(&dispatch("http", b"{not json", &context()));
    assert_eq!(response["error"]["kind"], "failed");
}

// Http is denied without allowlist.
#[test]
fn http_is_denied_without_allowlist() {
    let response = parse_response(&dispatch(
        "http",
        br#"{"url":"https://example.com"}"#,
        &context(),
    ));
    assert_eq!(response["error"]["kind"], "denied");
}

// Exec is denied without allowlist.
#[test]
fn exec_is_denied_without_allowlist() {
    let response = parse_response(&dispatch("exec", br#"{"program":"curl"}"#, &context()));
    assert_eq!(response["error"]["kind"], "denied");
}

// Parses log levels case insensitively.
#[test]
fn parses_log_levels_case_insensitively() {
    assert_eq!(LogLevel::parse("OFF"), Some(LogLevel::Off));
    assert_eq!(LogLevel::parse("error"), Some(LogLevel::Error));
    assert_eq!(LogLevel::parse("Warning"), Some(LogLevel::Warn));
    assert_eq!(LogLevel::parse(" info "), Some(LogLevel::Info));
    assert_eq!(LogLevel::parse("trace"), Some(LogLevel::Debug));
    assert_eq!(LogLevel::parse("nonsense"), None);
}

// Warn threshold hides info and allows errors.
#[test]
fn warn_threshold_hides_info_and_allows_errors() {
    let threshold = LogLevel::Warn;
    assert!(threshold.allows(LogLevel::Error));
    assert!(threshold.allows(LogLevel::Warn));
    assert!(!threshold.allows(LogLevel::Info));
    assert!(!threshold.allows(LogLevel::Debug));
}

// Off threshold hides everything.
#[test]
fn off_threshold_hides_everything() {
    assert!(!LogLevel::Off.allows(LogLevel::Error));
    assert!(!LogLevel::Off.allows(LogLevel::Info));
}

// Unknown wire levels are treated as info.
#[test]
fn unknown_wire_levels_are_treated_as_info() {
    assert_eq!(level_from_wire("banana"), LogLevel::Info);
}

// Version op reports protocol.
#[test]
fn version_op_reports_protocol() {
    let response = parse_response(&dispatch("version", b"{}", &context()));
    assert_eq!(response["ok"], Value::Bool(true));
    assert_eq!(response["value"]["protocol"], PROTOCOL_VERSION);
}

// Base64 round trip.
#[test]
fn base64_round_trip() {
    assert_eq!(to_base64(b"hello"), "aGVsbG8=");
    let decoded =
        parse_bytes(&json!({ "body_base64": "aGVsbG8=" }), "body_base64").expect("decode");
    assert_eq!(decoded.as_deref(), Some(&b"hello"[..]));
}
