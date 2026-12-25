use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One enabled layer and the fetch hooks it may run.
#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(default)]
pub struct LayerConfig {
    pub layer: String,
    pub hooks: Vec<LayerHook>,
    pub args: Option<Value>,
    /// Safety net in seconds for native layers. Unset uses the core default;
    /// `0` disables the cap. Wasm layers keep their manifest limit.
    pub timeout_secs: Option<u64>,
}

/// Fetch-pipeline hook stages a layer can opt into.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LayerHook {
    /// Transform the resolved config before probes and rendering.
    PreFetch,
    /// Transform the rendered content lines before effects and printing.
    PostRender,
}

impl LayerConfig {
    pub fn has_hook(&self, hook: LayerHook) -> bool {
        self.hooks.contains(&hook)
    }
}
