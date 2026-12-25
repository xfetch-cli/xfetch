//! Opaque prebuilt artifact resolved by an external runtime provider.

use serde_json::Value;

/// A prebuilt artifact resolved by an external runtime provider.
#[derive(Debug, Clone)]
pub struct PrebuiltExternal {
    pub runtime: String,
    pub layer: String,
    pub data: Value,
}
