//! Shared data types of the generic external guest-runtime seam.

use serde::Deserialize;

/// Which contract a guest is being invoked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuestKind {
    Plugin,
    Effect,
    Extension,
    Command,
    Layer,
}

impl GuestKind {
    /// Wire name used by the runtime protocol.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Plugin => "plugin",
            Self::Effect => "effect",
            Self::Extension => "extension",
            Self::Command => "command",
            Self::Layer => "layer",
        }
    }

    /// Parses a wire name; `None` when the value is unknown.
    #[cfg(test)]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "plugin" => Some(Self::Plugin),
            "effect" => Some(Self::Effect),
            "extension" => Some(Self::Extension),
            "command" => Some(Self::Command),
            "layer" => Some(Self::Layer),
            _ => None,
        }
    }
}

/// Manifest-derived display metadata for one guest artifact.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct GuestArtifactInfo {
    pub name: Option<String>,
    pub version: Option<String>,
    pub description: Option<String>,
    pub kind: Option<String>,
    #[allow(dead_code)]
    pub runtime_hint: Option<String>,
    #[serde(default)]
    pub timeout_ms: u64,
    #[serde(default)]
    pub capability_lines: Vec<String>,
    pub limits_line: Option<String>,
}

/// A runtime provider's view of one guest artifact.
#[derive(Debug, Clone, Deserialize)]
pub struct DescribedArtifact {
    pub handles: bool,
    pub runtime: String,
    pub manifest_source: Option<String>,
    pub info: Option<GuestArtifactInfo>,
}
