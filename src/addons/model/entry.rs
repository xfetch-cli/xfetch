use crate::config::{Config, EffectConfigList, ModuleConfig};
use crate::wasm::detect::is_wasm_file;
use crate::wasm::manifest::{self, Manifest, ManifestSource};
use std::path::{Path, PathBuf};

use super::kind::{AddonKind, AddonRuntime, fallback_kind};
use super::snippet;

/// Installed addon metadata assembled from the artifact and its manifest.
#[derive(Debug, Clone)]
pub struct AddonEntry {
    pub kind: AddonKind,
    pub name: String,
    pub path: PathBuf,
    pub runtime: AddonRuntime,
    pub manifest: Option<Manifest>,
    pub manifest_source: Option<String>,
    pub receipt: Option<crate::addons::receipt::InstallReceipt>,
    pub enabled: bool,
}

impl AddonEntry {
    /// Loads an installed addon. Missing manifests are valid: the runtime then
    /// applies the deny-by-default defaults.
    pub fn load(kind: AddonKind, name: &str, path: &Path, config: &Config) -> Self {
        let runtime = if is_wasm_file(path) {
            AddonRuntime::Wasm
        } else {
            AddonRuntime::Native
        };
        // Native addons have no embedded manifest; avoid reading large
        // binaries just to look for one.
        let loaded = if runtime == AddonRuntime::Wasm {
            manifest::load(path).ok()
        } else {
            None
        };
        let manifest = loaded.as_ref().and_then(|loaded| match loaded.source {
            ManifestSource::Default => None,
            _ => Some(loaded.manifest.clone()),
        });
        let manifest_source = loaded.map(|loaded| loaded.source.as_str().to_string());
        let receipt = crate::addons::receipt::InstallReceipt::load(kind, name);
        Self {
            kind,
            name: name.to_string(),
            path: path.to_path_buf(),
            runtime,
            manifest,
            manifest_source,
            receipt,
            enabled: is_enabled(kind, name, config),
        }
    }

    /// Manifest kind, falling back to the addon family.
    pub fn manifest_kind(&self) -> &str {
        self.manifest
            .as_ref()
            .and_then(|manifest| manifest.kind.as_deref())
            .unwrap_or_else(|| fallback_kind(self.kind))
    }

    pub fn version(&self) -> Option<&str> {
        self.manifest
            .as_ref()
            .and_then(|manifest| manifest.version.as_deref())
            .or_else(|| {
                self.receipt
                    .as_ref()
                    .and_then(|receipt| receipt.version.as_deref())
            })
    }

    pub fn description(&self) -> Option<&str> {
        self.manifest
            .as_ref()
            .and_then(|manifest| manifest.description.as_deref())
    }

    /// Human-readable capability summary. Native addons report the process
    /// boundary; wasm addons report the manifest allowlists.
    pub fn capability_lines(&self) -> Vec<String> {
        let Some(manifest) = &self.manifest else {
            return match self.runtime {
                AddonRuntime::Native => vec![
                    "Native process: runs unsandboxed with the current user's privileges."
                        .to_string(),
                ],
                AddonRuntime::Wasm => vec![
                    "No manifest: HTTP, exec, filesystem, environment and args are denied by default."
                        .to_string(),
                ],
            };
        };

        let capabilities = &manifest.capabilities;
        let mut lines = Vec::new();
        lines.push(format!(
            "HTTP allow: {}",
            join_or_none(&capabilities.http.allow)
        ));
        lines.push(format!(
            "Exec allow: {}",
            join_or_none(&capabilities.exec.allow)
        ));
        lines.push(format!(
            "Filesystem: {}",
            filesystem_summary(&capabilities.fs)
        ));
        lines.push(format!("Environment: {}", join_or_none(&capabilities.env)));
        lines.push(format!(
            "Args: {}",
            if capabilities.args {
                "allowed"
            } else {
                "denied"
            }
        ));
        lines
    }

    /// Runtime limits in a single line.
    pub fn limits_line(&self) -> Option<String> {
        let limits = self.manifest.as_ref()?.limits.clone();
        Some(format!(
            "timeout {} ms, memory {} MiB, output {} KiB, host calls {} KiB",
            limits.timeout_ms, limits.memory_mb, limits.output_kb, limits.host_call_kb
        ))
    }

    /// JSONC snippet that enables the addon in the user's config.
    pub fn config_snippet(&self) -> Vec<String> {
        snippet::config_snippet(self.kind, &self.name, Some(self.manifest_kind()))
    }
}

fn join_or_none(values: &[String]) -> String {
    if values.is_empty() {
        "none".to_string()
    } else {
        values.join(", ")
    }
}

fn filesystem_summary(entries: &[crate::wasm::manifest::FsEntry]) -> String {
    use crate::wasm::manifest::FsEntry;

    if entries.is_empty() {
        return "none".to_string();
    }

    entries
        .iter()
        .map(|entry| match entry {
            FsEntry::Path(path) => format!("{path} (read-only)"),
            FsEntry::Mount { host, guest, mode } => {
                format!("{host} -> {guest} ({mode:?})")
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub(crate) fn is_enabled(kind: AddonKind, name: &str, config: &Config) -> bool {
    match kind {
        AddonKind::Plugin => {
            let info_configured = config
                .info_plugins
                .iter()
                .any(|plugin| plugin.plugin == name);
            let info_rendered = modules_include_plugin(&config.modules, name);
            let logo_configured = config
                .logo_animation
                .as_ref()
                .and_then(|animation| animation.plugin.as_deref())
                == Some(name);
            (info_configured && info_rendered) || logo_configured
        }
        AddonKind::Effect => match &config.effects {
            Some(EffectConfigList::Single(effect)) => effect.plugin.as_deref() == Some(name),
            Some(EffectConfigList::Multiple(effects)) => effects
                .iter()
                .any(|effect| effect.plugin.as_deref() == Some(name)),
            None => false,
        },
        AddonKind::Extension => config
            .config_providers
            .iter()
            .any(|provider| provider.extension == name),
        AddonKind::Command => true,
        AddonKind::Layer => true,
    }
}

fn modules_include_plugin(modules: &[ModuleConfig], name: &str) -> bool {
    let key = format!("plugin:{name}");
    modules.iter().any(|module| match module {
        ModuleConfig::Simple(value) => value == &key,
        ModuleConfig::Group { modules, .. } => modules_include_plugin(modules, name),
    })
}
