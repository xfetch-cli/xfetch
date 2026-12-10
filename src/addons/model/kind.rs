use crate::effects::{
    default_effect_dir, effect_binary_name, effect_manifest_name, effect_wasm_name,
};
use crate::extensions::{
    default_extension_dir, extension_binary_name, extension_manifest_name, extension_wasm_name,
};
use crate::plugins::{
    default_plugin_dir, plugin_binary_name, plugin_manifest_name, plugin_wasm_name,
};
use std::fs;
use std::path::{Path, PathBuf};

/// The four installable addon families supported by the core.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddonKind {
    Plugin,
    Effect,
    Extension,
    Command,
    Layer,
}

impl AddonKind {
    /// Singular label used in messages.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Plugin => "plugin",
            Self::Effect => "effect",
            Self::Extension => "extension",
            Self::Command => "command",
            Self::Layer => "layer",
        }
    }

    /// Plural label used in list headers.
    pub const fn plural_label(self) -> &'static str {
        match self {
            Self::Plugin => "plugins",
            Self::Effect => "effects",
            Self::Extension => "extensions",
            Self::Command => "commands",
            Self::Layer => "layers",
        }
    }

    /// Installed binary prefix (`xfetch-plugin-`, ...).
    pub const fn prefix(self) -> &'static str {
        match self {
            Self::Plugin => "xfetch-plugin-",
            Self::Effect => "xfetch-effect-",
            Self::Extension => "xfetch-extension-",
            Self::Command => "xfetch-command-",
            Self::Layer => "xfetch-layer-",
        }
    }

    /// Default installation directory.
    pub fn directory(self) -> PathBuf {
        match self {
            Self::Plugin => default_plugin_dir(),
            Self::Effect => default_effect_dir(),
            Self::Extension => default_extension_dir(),
            Self::Command => crate::commands::default_command_dir(),
            Self::Layer => crate::layers::default_layer_dir(),
        }
    }

    /// Native executable name for `name`.
    pub fn binary_name(self, name: &str) -> String {
        match self {
            Self::Plugin => plugin_binary_name(name),
            Self::Effect => effect_binary_name(name),
            Self::Extension => extension_binary_name(name),
            Self::Command => crate::commands::command_binary_name(name),
            Self::Layer => crate::layers::layer_binary_name(name),
        }
    }

    /// Wasm artifact name for `name`.
    pub fn wasm_name(self, name: &str) -> String {
        match self {
            Self::Plugin => plugin_wasm_name(name),
            Self::Effect => effect_wasm_name(name),
            Self::Extension => extension_wasm_name(name),
            Self::Command => crate::commands::command_wasm_name(name),
            Self::Layer => crate::layers::layer_wasm_name(name),
        }
    }

    /// Sidecar manifest name for `name`.
    pub fn manifest_name(self, name: &str) -> String {
        match self {
            Self::Plugin => plugin_manifest_name(name),
            Self::Effect => effect_manifest_name(name),
            Self::Extension => extension_manifest_name(name),
            Self::Command => crate::commands::command_manifest_name(name),
            Self::Layer => crate::layers::layer_manifest_name(name),
        }
    }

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

/// How an installed addon runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddonRuntime {
    Native,
    Wasm,
}

impl AddonRuntime {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Native => "native",
            Self::Wasm => "wasm",
        }
    }
}

pub(super) fn fallback_kind(kind: AddonKind) -> &'static str {
    match kind {
        AddonKind::Plugin => "plugin",
        AddonKind::Effect => "effect",
        AddonKind::Extension => "config_provider",
        AddonKind::Command => "command",
        AddonKind::Layer => "layer",
    }
}
