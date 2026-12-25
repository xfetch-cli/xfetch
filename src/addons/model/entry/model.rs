use crate::addons::runtime::GuestArtifactInfo;
use std::path::PathBuf;

use super::super::kind::{AddonKind, AddonRuntime, fallback_kind};
use super::super::snippet;

/// Installed addon metadata assembled from the artifact and its manifest.
#[derive(Debug, Clone)]
pub struct AddonEntry {
    pub kind: AddonKind,
    pub name: String,
    pub path: PathBuf,
    pub runtime: AddonRuntime,
    pub manifest_source: Option<String>,
    pub(super) info: Option<GuestArtifactInfo>,
    pub receipt: Option<crate::addons::receipt::InstallReceipt>,
    pub enabled: bool,
}

impl AddonEntry {
    /// Manifest kind, falling back to the addon family.
    pub fn manifest_kind(&self) -> &str {
        self.info
            .as_ref()
            .and_then(|info| info.kind.as_deref())
            .unwrap_or_else(|| fallback_kind(self.kind))
    }

    pub fn version(&self) -> Option<&str> {
        self.info
            .as_ref()
            .and_then(|info| info.version.as_deref())
            .or_else(|| {
                self.receipt
                    .as_ref()
                    .and_then(|receipt| receipt.version.as_deref())
            })
    }

    pub fn description(&self) -> Option<&str> {
        self.info
            .as_ref()
            .and_then(|info| info.description.as_deref())
    }

    /// Human-readable capability summary. Native addons report the process
    /// boundary; guest addons report the manifest allowlists.
    pub fn capability_lines(&self) -> Vec<String> {
        if let Some(info) = &self.info {
            return info.capability_lines.clone();
        }
        if self.runtime.is_native() {
            vec!["Native process: runs unsandboxed with the current user's privileges.".to_string()]
        } else {
            vec![
                "No manifest: HTTP, exec, filesystem, environment and args are denied by default."
                    .to_string(),
            ]
        }
    }

    /// Runtime limits in a single line.
    pub fn limits_line(&self) -> Option<String> {
        self.info.as_ref().and_then(|info| info.limits_line.clone())
    }

    /// JSONC snippet that enables the addon in the user's config.
    pub fn config_snippet(&self) -> Vec<String> {
        snippet::config_snippet(self.kind, &self.name, Some(self.manifest_kind()))
    }
}
