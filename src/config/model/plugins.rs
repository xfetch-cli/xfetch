use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(default)]
pub struct InfoPluginConfig {
    pub plugin: String,
    pub args: Option<Value>,
    /// Safety net in seconds: the core kills the plugin process if it runs
    /// longer. Unset uses `subprocess::DEFAULT_GUEST_TIMEOUT_SECS`; `0`
    /// disables the cap. The plugin's own `with_timeout` budget is the
    /// primary control; this caps even uncooperative plugins.
    pub timeout_secs: Option<u64>,
}
