use super::path::same_path;
use super::types::{InstallReceipt, SCHEMA_VERSION};
use std::fs;
use std::path::{Path, PathBuf};

impl InstallReceipt {
    /// Reads the receipt next to the user's data directory, if present.
    pub fn load() -> Option<Self> {
        Self::load_from(&receipt_path()?)
    }

    /// Reads and validates a receipt from an explicit path.
    pub fn load_from(path: &Path) -> Option<Self> {
        let text = fs::read_to_string(path).ok()?;
        let receipt: Self = serde_json::from_str(&text).ok()?;
        (receipt.schema_version == SCHEMA_VERSION).then_some(receipt)
    }

    /// Whether this receipt describes `executable`.
    ///
    /// Paths are canonicalized when possible; Windows comparisons are
    /// case-insensitive and tolerate the `\\?\` verbatim prefix.
    pub fn matches_executable(&self, executable: &Path) -> bool {
        same_path(&self.path, executable)
    }
}

/// Location of the receipt for the current user.
pub fn receipt_path() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        dirs::data_local_dir().map(|dir| dir.join("xfetch").join("install.json"))
    }
    #[cfg(not(windows))]
    {
        dirs::config_dir().map(|dir| dir.join("xfetch").join("install.json"))
    }
}
