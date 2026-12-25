use serde::{Deserialize, Serialize};

/// One addon advertised by a repository catalog.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogEntry {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runtime: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub install: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest_runtime: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<serde_json::Value>,
    /// Repository URL override; the installer falls back to its family default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    /// Optional tag, branch or commit to build from.
    #[serde(rename = "ref", default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// SDK version used by the addon, for diagnostics and receipts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sdk_version: Option<String>,
    /// Minimum xfetch core version required by the addon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_xfetch_version: Option<String>,
    /// Category route that owns this layer when the catalog is routed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
}

impl CatalogEntry {
    pub fn install_name(&self) -> &str {
        self.install.as_deref().unwrap_or(&self.name)
    }

    pub(super) fn matches(&self, query: &str) -> bool {
        if query.is_empty() {
            return true;
        }
        let query = query.to_ascii_lowercase();
        let haystack = [
            self.name.as_str(),
            self.description.as_str(),
            self.kind.as_deref().unwrap_or_default(),
            self.runtime.as_deref().unwrap_or_default(),
            self.category.as_deref().unwrap_or_default(),
        ];
        haystack
            .iter()
            .any(|value| value.to_ascii_lowercase().contains(&query))
    }
}
