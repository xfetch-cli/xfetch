use crate::config::Config;
use std::path::Path;

use super::super::kind::{AddonKind, AddonRuntime};
use super::is_enabled;
use super::model::AddonEntry;

impl AddonEntry {
    /// Loads an installed addon. Missing manifests are valid: the runtime then
    /// applies the deny-by-default defaults.
    pub fn load(kind: AddonKind, name: &str, path: &Path, config: &Config) -> Self {
        let described = match crate::addons::runtime::describe_artifact(path) {
            Ok(Some(described)) if described.handles => Some(described),
            _ => None,
        };
        let (runtime, info, manifest_source) = match described {
            Some(described) => (
                AddonRuntime::external(described.runtime),
                described.info,
                described.manifest_source,
            ),
            None => {
                let runtime = match crate::addons::runtime::artifact_runtime(path) {
                    Some(id) => AddonRuntime::external(id),
                    None => AddonRuntime::native(),
                };
                (runtime, None, None)
            }
        };
        let receipt = crate::addons::receipt::InstallReceipt::load(kind, name);
        Self {
            kind,
            name: name.to_string(),
            path: path.to_path_buf(),
            runtime,
            manifest_source,
            info,
            receipt,
            enabled: is_enabled(kind, name, config),
        }
    }
}
