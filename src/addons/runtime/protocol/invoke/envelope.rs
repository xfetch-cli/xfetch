use serde::Deserialize;
use serde_json::Value;

/// Runtime provider protocol identifier.
pub(super) const PROTOCOL: &str = "xfetch-runtime/1";

#[derive(Debug, Deserialize)]
pub(super) struct Envelope {
    pub(super) protocol: String,
    pub(super) ok: bool,
    #[serde(default)]
    pub(super) result: Option<Value>,
    #[serde(default)]
    pub(super) error: Option<String>,
}
