//! Installed addon activation state for the TUI.
//!
//! Only installed addons are listed; toggling writes the corresponding config
//! entries (`info_plugins`, `logo_animation`, `effects`, `config_providers`).
//! Plugin modules are handled by `ModulePlan`.

use crate::addons::model::{AddonEntry, AddonKind};
use crate::config::{
    Config, ConfigProviderConfig, EffectConfig, EffectConfigList, InfoPluginConfig,
    LogoAnimationConfig,
};

#[derive(Debug, Clone)]
pub(crate) struct AddonItem {
    pub name: String,
    pub kind: String,
}

#[derive(Clone)]
pub(crate) struct AddonState {
    pub plugins: Vec<AddonItem>,
    pub effects: Vec<AddonItem>,
    pub extensions: Vec<AddonItem>,
    pub info_plugins: Vec<InfoPluginConfig>,
    pub logo_animation: Option<LogoAnimationConfig>,
    pub effect_configs: Vec<EffectConfig>,
    pub providers: Vec<ConfigProviderConfig>,
}

impl AddonState {
    pub(crate) fn new(config: &Config) -> Self {
        let mut plugins: Vec<AddonItem> = crate::plugins::list_plugins()
            .unwrap_or_default()
            .into_iter()
            .map(|(name, path)| {
                let entry = AddonEntry::load(AddonKind::Plugin, &name, &path, config);
                AddonItem {
                    name,
                    kind: entry.manifest_kind().to_string(),
                }
            })
            .collect();
        plugins.sort_by(|a, b| a.name.cmp(&b.name));

        let mut effects: Vec<AddonItem> = crate::effects::list_effects()
            .unwrap_or_default()
            .into_iter()
            .map(|(name, _)| AddonItem {
                name,
                kind: "effect".to_string(),
            })
            .collect();
        effects.sort_by(|a, b| a.name.cmp(&b.name));

        let mut extensions: Vec<AddonItem> = crate::extensions::list_extensions()
            .unwrap_or_default()
            .into_iter()
            .map(|(name, _)| AddonItem {
                name,
                kind: "config_provider".to_string(),
            })
            .collect();
        extensions.sort_by(|a, b| a.name.cmp(&b.name));

        Self {
            plugins,
            effects,
            extensions,
            info_plugins: config.info_plugins.clone(),
            logo_animation: config.logo_animation.clone(),
            effect_configs: config.effects_list().into_iter().cloned().collect(),
            providers: config.config_providers.clone(),
        }
    }

    pub(crate) fn plugin_active(&self, name: &str) -> bool {
        self.info_plugins.iter().any(|plugin| plugin.plugin == name)
            || self
                .logo_animation
                .as_ref()
                .and_then(|animation| animation.plugin.as_deref())
                == Some(name)
    }

    pub(crate) fn toggle_plugin(&mut self, item: &AddonItem) {
        if self.plugin_active(&item.name) {
            self.info_plugins
                .retain(|plugin| plugin.plugin != item.name);
            if self
                .logo_animation
                .as_ref()
                .and_then(|animation| animation.plugin.as_deref())
                == Some(item.name.as_str())
            {
                self.logo_animation = None;
            }
        } else if item.kind == "logo_animation" {
            self.logo_animation = Some(LogoAnimationConfig {
                plugin: Some(item.name.clone()),
                ..LogoAnimationConfig::default()
            });
        } else {
            self.info_plugins.push(InfoPluginConfig {
                plugin: item.name.clone(),
                ..InfoPluginConfig::default()
            });
        }
    }

    pub(crate) fn effect_active(&self, name: &str) -> bool {
        self.effect_configs
            .iter()
            .any(|effect| effect.plugin.as_deref() == Some(name))
    }

    pub(crate) fn toggle_effect(&mut self, name: &str) {
        if self.effect_active(name) {
            self.effect_configs
                .retain(|effect| effect.plugin.as_deref() != Some(name));
        } else {
            self.effect_configs.push(EffectConfig {
                plugin: Some(name.to_string()),
                ..EffectConfig::default()
            });
        }
    }

    pub(crate) fn extension_active(&self, name: &str) -> bool {
        self.providers
            .iter()
            .any(|provider| provider.extension == name)
    }

    pub(crate) fn toggle_extension(&mut self, name: &str) {
        if self.extension_active(name) {
            self.providers.retain(|provider| provider.extension != name);
        } else {
            self.providers.push(ConfigProviderConfig {
                extension: name.to_string(),
                ..ConfigProviderConfig::default()
            });
        }
    }

    pub(crate) fn effects_value(&self) -> Option<EffectConfigList> {
        if self.effect_configs.is_empty() {
            None
        } else {
            Some(EffectConfigList::Multiple(self.effect_configs.clone()))
        }
    }

    pub(crate) fn extras(&self, base: &Config) -> Vec<(&'static str, serde_json::Value)> {
        let mut out = Vec::new();
        if self.info_plugins != base.info_plugins {
            out.push((
                "info_plugins",
                serde_json::to_value(&self.info_plugins).unwrap_or_default(),
            ));
        }
        if self.logo_animation != base.logo_animation {
            out.push((
                "logo_animation",
                serde_json::to_value(&self.logo_animation).unwrap_or(serde_json::Value::Null),
            ));
        }
        if self.effects_value() != base.effects {
            out.push((
                "effects",
                serde_json::to_value(self.effects_value()).unwrap_or(serde_json::Value::Null),
            ));
        }
        if self.providers != base.config_providers {
            out.push((
                "config_providers",
                serde_json::to_value(&self.providers).unwrap_or_default(),
            ));
        }
        out
    }
}

#[cfg(test)]
mod tests;
