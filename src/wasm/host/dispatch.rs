//! Host-call dispatch for the JSON bridge and typed component bindings.

use super::logging::log_message;
use super::protocol::PROTOCOL_VERSION;
use super::types::{HostCallError, HostCallResult, HostContext, HostErrorKind};
use super::{exec, http};
use serde_json::{Value, json};

/// Dispatches one host call and returns the JSON response bytes.
///
/// `args` is the raw JSON argument object; an empty slice is treated as JSON
/// `null`.
pub fn dispatch(op: &str, args: &[u8], ctx: &HostContext) -> Vec<u8> {
    let parsed: Value = if args.is_empty() {
        Value::Null
    } else {
        match serde_json::from_slice(args) {
            Ok(value) => value,
            Err(err) => {
                return error_json(HostCallError::failed(format!(
                    "host_call arguments are not valid JSON: {}",
                    err
                )));
            }
        }
    };

    match dispatch_value(op, &parsed, ctx) {
        Ok(value) => serde_json::to_vec(&json!({ "ok": true, "value": value }))
            .unwrap_or_else(|_| error_json(HostCallError::failed("failed to serialize response"))),
        Err(err) => error_json(err),
    }
}

/// Dispatches one host operation against parsed JSON arguments.
///
/// Shared by the core-module JSON bridge and the typed component bindings so
/// capabilities behave identically for both guest shapes.
pub fn dispatch_value(op: &str, args: &Value, ctx: &HostContext) -> HostCallResult {
    match op {
        "http" => http::request(args, ctx),
        "exec" => exec::run(args, ctx),
        "log" => {
            log(ctx, args);
            Ok(json!({}))
        }
        "version" => Ok(json!({
            "runtime": "wasmtime",
            "protocol": PROTOCOL_VERSION,
            "xfetch": env!("CARGO_PKG_VERSION"),
            "guest_kind": ctx.kind.as_str(),
        })),
        other => Err(HostCallError::new(
            HostErrorKind::Unsupported,
            format!("unknown host op '{}'", other),
        )),
    }
}

/// Serializes an error response.
fn error_json(err: HostCallError) -> Vec<u8> {
    json!({
        "ok": false,
        "error": { "kind": err.kind.as_str(), "message": err.message }
    })
    .to_string()
    .into_bytes()
}

/// Writes a guest log line to stderr, prefixed with the guest name.
fn log(ctx: &HostContext, args: &Value) {
    let level = args.get("level").and_then(Value::as_str).unwrap_or("info");
    let message = args
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or_default();
    log_message(&ctx.name, level, message);
}
