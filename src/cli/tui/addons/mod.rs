//! Installed addon activation state for the TUI.
//!
//! Only installed addons are listed; toggling writes the corresponding config
//! entries (`info_plugins`, `logo_animation`, `effects`, `config_providers`).
//! Plugin modules are handled by `ModulePlan`. Addon options are edited in
//! place so unrelated JSONC stays untouched.

mod effects;
mod extensions;
mod layers;
mod plugins;
mod values;

use values::addon_item;

use crate::addons::model::{AddonEntry, AddonKind};
use crate::cli::tui::fields::{AddonField, LayerField};
use crate::config::{
    Config, ConfigProviderConfig, EffectConfig, EffectConfigList, FramePaths, InfoPluginConfig,
    LayerConfig, LayerHook, LogoAnimationConfig,
};
use serde_json::Value;

#[derive(Debug, Clone)]
pub(crate) struct AddonItem {
    pub name: String,
    pub kind: String,
    pub description: Option<String>,
}

#[derive(Clone)]
pub(crate) struct AddonState {
    pub plugins: Vec<AddonItem>,
    pub effects: Vec<AddonItem>,
    pub extensions: Vec<AddonItem>,
    pub commands: Vec<AddonItem>,
    pub layers: Vec<AddonItem>,
    pub info_plugins: Vec<InfoPluginConfig>,
    pub logo_animation: Option<LogoAnimationConfig>,
    pub effect_configs: Vec<EffectConfig>,
    pub providers: Vec<ConfigProviderConfig>,
    pub layer_configs: Vec<LayerConfig>,
    effects_multiple: bool,
}

impl AddonState {
    pub(crate) fn new(config: &Config) -> Self {
        let mut plugins: Vec<AddonItem> = crate::plugins::list_plugins()
            .unwrap_or_default()
            .into_iter()
            .map(|(name, path)| addon_item(AddonKind::Plugin, name, &path, config))
            .collect();
        plugins.sort_by(|a, b| a.name.cmp(&b.name));

        let mut effects: Vec<AddonItem> = crate::effects::list_effects()
            .unwrap_or_default()
            .into_iter()
            .map(|(name, path)| addon_item(AddonKind::Effect, name, &path, config))
            .collect();
        effects.sort_by(|a, b| a.name.cmp(&b.name));

        let mut extensions: Vec<AddonItem> = crate::extensions::list_extensions()
            .unwrap_or_default()
            .into_iter()
            .map(|(name, path)| addon_item(AddonKind::Extension, name, &path, config))
            .collect();
        extensions.sort_by(|a, b| a.name.cmp(&b.name));

        let mut commands: Vec<AddonItem> = crate::commands::list_commands()
            .unwrap_or_default()
            .into_iter()
            .map(|(name, path)| addon_item(AddonKind::Command, name, &path, config))
            .collect();
        commands.sort_by(|a, b| a.name.cmp(&b.name));

        let mut layers: Vec<AddonItem> = crate::layers::list_layers()
            .unwrap_or_default()
            .into_iter()
            .map(|(name, path)| addon_item(AddonKind::Layer, name, &path, config))
            .collect();
        layers.sort_by(|a, b| a.name.cmp(&b.name));

        Self {
            plugins,
            effects,
            extensions,
            commands,
            layers,
            info_plugins: config.info_plugins.clone(),
            logo_animation: config.logo_animation.clone(),
            effect_configs: config.effects_list().into_iter().cloned().collect(),
            providers: config.config_providers.clone(),
            layer_configs: config.layers.clone(),
            effects_multiple: matches!(config.effects, Some(EffectConfigList::Multiple(_))),
        }
    }
}

#[cfg(test)]
mod tests;
