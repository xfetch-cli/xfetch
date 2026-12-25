use std::fs;
use std::path::{Path, PathBuf};

use super::family::AddonKind;

impl AddonKind {
    /// Install receipt name for `name`.
    pub fn receipt_name(self, name: &str) -> String {
        format!("{}{}.install.json", self.prefix(), name)
    }

    /// Install receipt path for `name`.
    pub fn receipt_path(self, name: &str) -> PathBuf {
        self.directory().join(self.receipt_name(name))
    }

    /// Backup path used by update/rollback for an installed artifact.
    pub fn backup_path(self, path: &Path) -> PathBuf {
        let file_name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("addon");
        path.with_file_name(format!("{}.bak", file_name))
    }

    /// Finds the installed native or wasm artifact in the default directory.
    pub fn installed_path(self, name: &str) -> Option<PathBuf> {
        let directory = self.directory();
        let binary = directory.join(self.binary_name(name));
        if binary.is_file() {
            return Some(binary);
        }
        let wasm = directory.join(self.wasm_name(name));
        wasm.is_file().then_some(wasm)
    }

    /// Removes the native artifact, if present. Used after installing wasm so
    /// the stale native binary cannot shadow the new runtime.
    pub fn remove_native_artifact(self, name: &str) {
        let _ = fs::remove_file(self.directory().join(self.binary_name(name)));
    }

    /// Removes the wasm artifact and its sidecar manifest, if present. Used
    /// after installing a native artifact so the stale wasm cannot shadow it.
    pub fn remove_wasm_artifact(self, name: &str) {
        let directory = self.directory();
        let _ = fs::remove_file(directory.join(self.wasm_name(name)));
        let _ = fs::remove_file(directory.join(self.manifest_name(name)));
    }
}
