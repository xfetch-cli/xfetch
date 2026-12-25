/// A resolved prebuilt artifact ready to download.
#[derive(Debug, Clone)]
pub enum PrebuiltArtifact {
    /// Guest artifact resolved and installed by an installed runtime layer.
    External(crate::addons::runtime::PrebuiltExternal),
    /// Native executable for the current target.
    Native {
        url: String,
        sha256: String,
        target: String,
        manifest: Option<serde_json::Value>,
    },
}

impl PrebuiltArtifact {
    pub fn runtime(&self) -> &str {
        match self {
            Self::External(ext) => &ext.runtime,
            Self::Native { .. } => "native",
        }
    }
}
