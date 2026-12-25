use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::config::Config;

/// Intro effect applied to the content lines (`"effects"` in config). The
/// effect plugin receives the rendered lines and returns per-frame variants
/// (`xfetch-effect-api`); opt-in — nothing happens when the binary is missing.
#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(default)]
pub struct EffectConfig {
    pub plugin: Option<String>,
    pub style: Option<String>,
    pub duration_ms: Option<u64>,
    pub fps: Option<u64>,
    pub args: Option<Value>,
    /// Safety net in seconds: the core kills the effect process if it runs
    /// longer. Unset uses `subprocess::DEFAULT_GUEST_TIMEOUT_SECS`; `0`
    /// disables the cap. The effect's own `with_timeout` budget is the
    /// primary control.
    pub timeout_secs: Option<u64>,
}

/// The `"effects"` config value: a single effect or a list of effects played
/// in sequence. Kept untagged so existing single-object configs keep working.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(untagged)]
pub enum EffectConfigList {
    Single(EffectConfig),
    Multiple(Vec<EffectConfig>),
}

impl Config {
    /// The configured effects in play order (empty when none configured).
    pub fn effects_list(&self) -> Vec<&EffectConfig> {
        match &self.effects {
            None => Vec::new(),
            Some(EffectConfigList::Single(cfg)) => vec![cfg],
            Some(EffectConfigList::Multiple(list)) => list.iter().collect(),
        }
    }
}
