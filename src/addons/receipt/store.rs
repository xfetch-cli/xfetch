use crate::addons::model::AddonKind;
use std::fs;
use std::path::{Path, PathBuf};

use super::model::{InstallReceipt, SCHEMA_VERSION};

impl InstallReceipt {
    /// Location of the receipt for an installed addon.
    pub fn path(kind: AddonKind, name: &str) -> PathBuf {
        kind.receipt_path(name)
    }

    /// Loads the receipt for `name`, if present and valid.
    pub fn load(kind: AddonKind, name: &str) -> Option<Self> {
        Self::load_from(&Self::path(kind, name))
    }

    /// Loads and validates a receipt from an explicit path.
    pub fn load_from(path: &Path) -> Option<Self> {
        let text = fs::read_to_string(path).ok()?;
        let receipt: Self = serde_json::from_str(&text).ok()?;
        (receipt.schema_version == SCHEMA_VERSION).then_some(receipt)
    }

    /// Writes the receipt atomically.
    pub fn write(&self, kind: AddonKind, name: &str) -> Result<(), String> {
        self.write_to(&Self::path(kind, name))
    }

    /// Writes the receipt atomically to an explicit path.
    pub fn write_to(&self, path: &Path) -> Result<(), String> {
        let bytes = serde_json::to_vec_pretty(self)
            .map_err(|err| format!("Failed to serialize install receipt: {}", err))?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|err| format!("Failed to create '{}': {}", parent.display(), err))?;
        }
        crate::atomic_fs::write_atomic(path, &bytes)
            .map_err(|err| format!("Failed to write '{}': {}", path.display(), err))
    }
}
