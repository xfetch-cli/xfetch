use super::family::AddonKind;

/// How an installed addon runs.
///
/// `native` is the built-in process runner; any other id is resolved by an
/// installed guest runtime layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddonRuntime(String);

impl AddonRuntime {
    pub fn native() -> Self {
        Self("native".to_string())
    }

    pub fn external(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn is_native(&self) -> bool {
        self.0 == "native"
    }
}

pub(crate) fn fallback_kind(kind: AddonKind) -> &'static str {
    match kind {
        AddonKind::Plugin => "plugin",
        AddonKind::Effect => "effect",
        AddonKind::Extension => "config_provider",
        AddonKind::Command => "command",
        AddonKind::Layer => "layer",
    }
}
