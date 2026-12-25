use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(default)]
pub struct ConfigProviderConfig {
    pub extension: String,
    pub args: Option<Value>,
    /// Safety net in seconds: the core kills the extension process if it
    /// runs longer. Unset uses `subprocess::DEFAULT_GUEST_TIMEOUT_SECS`; `0`
    /// disables the cap. The extension's own `with_timeout` budget is the
    /// primary control; this caps even uncooperative extensions.
    pub timeout_secs: Option<u64>,
}
