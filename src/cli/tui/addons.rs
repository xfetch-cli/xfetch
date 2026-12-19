//! Installed addon activation state for the TUI.
//!
//! Only installed addons are listed; toggling writes the corresponding config
//! entries (`info_plugins`, `logo_animation`, `effects`, `config_providers`).
//! Plugin modules are handled by `ModulePlan`. Addon options are edited in
//! place so unrelated JSONC stays untouched.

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

    pub(crate) fn plugin_fields(&self, index: usize) -> &'static [AddonField] {
        match self.plugins.get(index) {
            Some(item) if item.kind == "logo_animation" => &AddonField::LOGO_ANIMATION,
            _ => &AddonField::INFO_PLUGIN,
        }
    }

    pub(crate) fn plugin_option(&self, index: usize, field: AddonField) -> String {
        let Some(item) = self.plugins.get(index) else {
            return String::new();
        };
        if item.kind == "logo_animation" {
            let config = self
                .logo_animation
                .as_ref()
                .filter(|animation| animation.plugin.as_deref() == Some(item.name.as_str()));
            return logo_option(config, field);
        }
        let config = self
            .info_plugins
            .iter()
            .find(|plugin| plugin.plugin == item.name);
        match (field, config) {
            (AddonField::Args, Some(config)) => json_option(&config.args),
            (AddonField::TimeoutSecs, Some(config)) => number_option(config.timeout_secs),
            _ => String::new(),
        }
    }

    pub(crate) fn set_plugin_option(
        &mut self,
        index: usize,
        field: AddonField,
        value: &str,
    ) -> Result<(), String> {
        let Some(item) = self.plugins.get(index).cloned() else {
            return Err("plugin no longer exists".to_string());
        };
        if item.kind == "logo_animation" {
            match field {
                AddonField::Style => {
                    let parsed = optional_string(value);
                    self.ensure_logo_animation(&item.name).style = parsed;
                }
                AddonField::DurationMs => {
                    let parsed = parse_number_option(value)?;
                    self.ensure_logo_animation(&item.name).duration_ms = parsed;
                }
                AddonField::Fps => {
                    let parsed = parse_number_option(value)?;
                    self.ensure_logo_animation(&item.name).fps = parsed;
                }
                AddonField::Loop => {
                    let parsed = parse_bool(value, "loop")?;
                    self.ensure_logo_animation(&item.name).loop_enabled = Some(parsed);
                }
                AddonField::TimeoutSecs => {
                    let parsed = parse_number_option(value)?;
                    self.ensure_logo_animation(&item.name).timeout_secs = parsed;
                }
                AddonField::FramesPath => {
                    let parsed = parse_frame_path(value)?;
                    self.ensure_logo_animation(&item.name).frames_path = parsed;
                }
                AddonField::Args => {
                    return Err("args is not a logo animation option".to_string());
                }
            }
            return Ok(());
        }
        match field {
            AddonField::Args => {
                let parsed = parse_json_option(value)?;
                self.ensure_info_plugin(&item.name).args = parsed;
            }
            AddonField::TimeoutSecs => {
                let parsed = parse_number_option(value)?;
                self.ensure_info_plugin(&item.name).timeout_secs = parsed;
            }
            _ => return Err(format!("{} is not an info plugin option", field.label())),
        }
        Ok(())
    }

    pub(crate) fn toggle_plugin_option(
        &mut self,
        index: usize,
        field: AddonField,
    ) -> Result<(), String> {
        let Some(item) = self.plugins.get(index).cloned() else {
            return Err("plugin no longer exists".to_string());
        };
        if item.kind != "logo_animation" || field != AddonField::Loop {
            return Err(format!("{} is not a toggle", field.label()));
        }
        let config = self.ensure_logo_animation(&item.name);
        config.loop_enabled = Some(!config.loop_enabled.unwrap_or(false));
        Ok(())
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

    pub(crate) fn effect_option(&self, index: usize, field: AddonField) -> String {
        let Some(item) = self.effects.get(index) else {
            return String::new();
        };
        let config = self
            .effect_configs
            .iter()
            .find(|effect| effect.plugin.as_deref() == Some(item.name.as_str()));
        match (field, config) {
            (AddonField::Args, Some(config)) => json_option(&config.args),
            (AddonField::Style, Some(config)) => config.style.clone().unwrap_or_default(),
            (AddonField::DurationMs, Some(config)) => number_option(config.duration_ms),
            (AddonField::Fps, Some(config)) => number_option(config.fps),
            (AddonField::TimeoutSecs, Some(config)) => number_option(config.timeout_secs),
            _ => String::new(),
        }
    }

    pub(crate) fn set_effect_option(
        &mut self,
        index: usize,
        field: AddonField,
        value: &str,
    ) -> Result<(), String> {
        let Some(item) = self.effects.get(index).cloned() else {
            return Err("effect no longer exists".to_string());
        };
        match field {
            AddonField::Args => {
                let parsed = parse_json_option(value)?;
                self.ensure_effect(&item.name).args = parsed;
            }
            AddonField::Style => {
                let parsed = optional_string(value);
                self.ensure_effect(&item.name).style = parsed;
            }
            AddonField::DurationMs => {
                let parsed = parse_number_option(value)?;
                self.ensure_effect(&item.name).duration_ms = parsed;
            }
            AddonField::Fps => {
                let parsed = parse_number_option(value)?;
                self.ensure_effect(&item.name).fps = parsed;
            }
            AddonField::TimeoutSecs => {
                let parsed = parse_number_option(value)?;
                self.ensure_effect(&item.name).timeout_secs = parsed;
            }
            AddonField::Loop => return Err("loop is not an effect option".to_string()),
            AddonField::FramesPath => return Err("frames_path is not an effect option".to_string()),
        }
        Ok(())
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

    pub(crate) fn extension_option(&self, index: usize, field: AddonField) -> String {
        let Some(item) = self.extensions.get(index) else {
            return String::new();
        };
        let config = self
            .providers
            .iter()
            .find(|provider| provider.extension == item.name);
        match (field, config) {
            (AddonField::Args, Some(config)) => json_option(&config.args),
            (AddonField::TimeoutSecs, Some(config)) => number_option(config.timeout_secs),
            _ => String::new(),
        }
    }

    pub(crate) fn set_extension_option(
        &mut self,
        index: usize,
        field: AddonField,
        value: &str,
    ) -> Result<(), String> {
        let Some(item) = self.extensions.get(index).cloned() else {
            return Err("extension no longer exists".to_string());
        };
        match field {
            AddonField::Args => {
                let parsed = parse_json_option(value)?;
                self.ensure_provider(&item.name).args = parsed;
            }
            AddonField::TimeoutSecs => {
                let parsed = parse_number_option(value)?;
                self.ensure_provider(&item.name).timeout_secs = parsed;
            }
            _ => return Err(format!("{} is not an extension option", field.label())),
        }
        Ok(())
    }

    pub(crate) fn layer_config(&self, name: &str) -> Option<&LayerConfig> {
        self.layer_configs.iter().find(|layer| layer.layer == name)
    }

    pub(crate) fn layer_hooks(&self, name: &str) -> Vec<LayerHook> {
        self.layer_config(name)
            .map(|layer| layer.hooks.clone())
            .unwrap_or_default()
    }

    pub(crate) fn toggle_layer_hook(&mut self, name: &str, hook: LayerHook) {
        if let Some(index) = self
            .layer_configs
            .iter()
            .position(|layer| layer.layer == name)
        {
            let hooks = &mut self.layer_configs[index].hooks;
            if hooks.contains(&hook) {
                hooks.retain(|item| *item != hook);
            } else {
                hooks.push(hook);
            }
            if self.layer_configs[index].hooks.is_empty()
                && self.layer_configs[index].args.is_none()
                && self.layer_configs[index].timeout_secs.is_none()
            {
                self.layer_configs.remove(index);
            }
        } else {
            self.layer_configs.push(LayerConfig {
                layer: name.to_string(),
                hooks: vec![hook],
                ..LayerConfig::default()
            });
        }
    }

    pub(crate) fn layer_option(&self, index: usize, field: LayerField) -> String {
        let Some(item) = self.layers.get(index) else {
            return String::new();
        };
        let Some(config) = self.layer_config(&item.name) else {
            return match field {
                LayerField::PreFetch | LayerField::PostRender => "off".to_string(),
                _ => String::new(),
            };
        };
        match field {
            LayerField::PreFetch => {
                if config.hooks.contains(&LayerHook::PreFetch) {
                    "on".to_string()
                } else {
                    "off".to_string()
                }
            }
            LayerField::PostRender => {
                if config.hooks.contains(&LayerHook::PostRender) {
                    "on".to_string()
                } else {
                    "off".to_string()
                }
            }
            LayerField::Args => json_option(&config.args),
            LayerField::TimeoutSecs => number_option(config.timeout_secs),
        }
    }

    pub(crate) fn set_layer_option(
        &mut self,
        index: usize,
        field: LayerField,
        value: &str,
    ) -> Result<(), String> {
        let Some(item) = self.layers.get(index).cloned() else {
            return Err("layer no longer exists".to_string());
        };
        match field {
            LayerField::PreFetch | LayerField::PostRender => {
                Err(format!("{} is a toggle", field.label()))
            }
            LayerField::Args => {
                let parsed = parse_json_option(value)?;
                self.ensure_layer(&item.name).args = parsed;
                self.prune_layer(&item.name);
                Ok(())
            }
            LayerField::TimeoutSecs => {
                let parsed = parse_number_option(value)?;
                self.ensure_layer(&item.name).timeout_secs = parsed;
                self.prune_layer(&item.name);
                Ok(())
            }
        }
    }

    pub(crate) fn toggle_layer_field(
        &mut self,
        index: usize,
        field: LayerField,
    ) -> Result<(), String> {
        let Some(item) = self.layers.get(index).cloned() else {
            return Err("layer no longer exists".to_string());
        };
        match field {
            LayerField::PreFetch => {
                self.toggle_layer_hook(&item.name, LayerHook::PreFetch);
                Ok(())
            }
            LayerField::PostRender => {
                self.toggle_layer_hook(&item.name, LayerHook::PostRender);
                Ok(())
            }
            _ => Err(format!("{} is not a toggle", field.label())),
        }
    }

    fn ensure_layer(&mut self, name: &str) -> &mut LayerConfig {
        if let Some(index) = self
            .layer_configs
            .iter()
            .position(|layer| layer.layer == name)
        {
            return &mut self.layer_configs[index];
        }
        self.layer_configs.push(LayerConfig {
            layer: name.to_string(),
            ..LayerConfig::default()
        });
        self.layer_configs.last_mut().expect("just pushed")
    }

    fn prune_layer(&mut self, name: &str) {
        if let Some(index) = self
            .layer_configs
            .iter()
            .position(|layer| layer.layer == name)
        {
            let layer = &self.layer_configs[index];
            if layer.hooks.is_empty() && layer.args.is_none() && layer.timeout_secs.is_none() {
                self.layer_configs.remove(index);
            }
        }
    }

    pub(crate) fn effects_value(&self) -> Option<EffectConfigList> {
        if self.effect_configs.is_empty() {
            None
        } else if self.effects_multiple || self.effect_configs.len() > 1 {
            Some(EffectConfigList::Multiple(self.effect_configs.clone()))
        } else {
            Some(EffectConfigList::Single(self.effect_configs[0].clone()))
        }
    }

    pub(crate) fn extras(&self, base: &Config) -> Vec<(&'static str, Value)> {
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
        if self.layer_configs != base.layers {
            out.push((
                "layers",
                serde_json::to_value(&self.layer_configs).unwrap_or_default(),
            ));
        }
        out
    }

    fn ensure_info_plugin(&mut self, name: &str) -> &mut InfoPluginConfig {
        if let Some(index) = self
            .info_plugins
            .iter()
            .position(|plugin| plugin.plugin == name)
        {
            return &mut self.info_plugins[index];
        }
        self.info_plugins.push(InfoPluginConfig {
            plugin: name.to_string(),
            ..InfoPluginConfig::default()
        });
        self.info_plugins.last_mut().expect("just pushed")
    }

    fn ensure_logo_animation(&mut self, name: &str) -> &mut LogoAnimationConfig {
        let matches = self
            .logo_animation
            .as_ref()
            .and_then(|animation| animation.plugin.as_deref())
            == Some(name);
        if !matches {
            self.logo_animation = Some(LogoAnimationConfig {
                plugin: Some(name.to_string()),
                ..LogoAnimationConfig::default()
            });
        }
        self.logo_animation.as_mut().expect("just ensured")
    }

    fn ensure_effect(&mut self, name: &str) -> &mut EffectConfig {
        if let Some(index) = self
            .effect_configs
            .iter()
            .position(|effect| effect.plugin.as_deref() == Some(name))
        {
            return &mut self.effect_configs[index];
        }
        self.effect_configs.push(EffectConfig {
            plugin: Some(name.to_string()),
            ..EffectConfig::default()
        });
        if self.effect_configs.len() > 1 {
            self.effects_multiple = true;
        }
        self.effect_configs.last_mut().expect("just pushed")
    }

    fn ensure_provider(&mut self, name: &str) -> &mut ConfigProviderConfig {
        if let Some(index) = self
            .providers
            .iter()
            .position(|provider| provider.extension == name)
        {
            return &mut self.providers[index];
        }
        self.providers.push(ConfigProviderConfig {
            extension: name.to_string(),
            ..ConfigProviderConfig::default()
        });
        self.providers.last_mut().expect("just pushed")
    }
}

fn addon_item(kind: AddonKind, name: String, path: &std::path::Path, config: &Config) -> AddonItem {
    let entry = AddonEntry::load(kind, &name, path, config);
    AddonItem {
        name,
        kind: entry.manifest_kind().to_string(),
        description: entry.description().map(str::to_string),
    }
}

fn logo_option(config: Option<&LogoAnimationConfig>, field: AddonField) -> String {
    let Some(config) = config else {
        return String::new();
    };
    match field {
        AddonField::Style => config.style.clone().unwrap_or_default(),
        AddonField::DurationMs => number_option(config.duration_ms),
        AddonField::Fps => number_option(config.fps),
        AddonField::Loop => config.loop_enabled.unwrap_or(false).to_string(),
        AddonField::TimeoutSecs => number_option(config.timeout_secs),
        AddonField::FramesPath => frame_path_option(config),
        AddonField::Args => String::new(),
    }
}

fn frame_path_option(config: &LogoAnimationConfig) -> String {
    match &config.frames_path {
        Some(FramePaths::Single(path)) => path.clone(),
        Some(FramePaths::Multiple(paths)) => serde_json::to_string(paths).unwrap_or_default(),
        None => String::new(),
    }
}

fn parse_frame_path(value: &str) -> Result<Option<FramePaths>, String> {
    if value.trim().is_empty() {
        return Ok(None);
    }
    if value.trim_start().starts_with('[') {
        let paths: Vec<String> = serde_json::from_str(value)
            .map_err(|_| "frames_path must be a path or a JSON string array".to_string())?;
        if paths.is_empty() {
            Ok(None)
        } else {
            Ok(Some(FramePaths::Multiple(paths)))
        }
    } else {
        Ok(Some(FramePaths::Single(value.to_string())))
    }
}

fn json_option(value: &Option<Value>) -> String {
    value
        .as_ref()
        .and_then(|value| serde_json::to_string(value).ok())
        .unwrap_or_default()
}

fn number_option<T: ToString>(value: Option<T>) -> String {
    value.map(|value| value.to_string()).unwrap_or_default()
}

fn optional_string(value: &str) -> Option<String> {
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

fn parse_json_option(value: &str) -> Result<Option<Value>, String> {
    if value.trim().is_empty() {
        return Ok(None);
    }
    serde_json::from_str::<Value>(value)
        .map(Some)
        .map_err(|err| format!("args must be valid JSON: {err}"))
}

fn parse_number_option<T>(value: &str) -> Result<Option<T>, String>
where
    T: std::str::FromStr,
{
    if value.trim().is_empty() {
        return Ok(None);
    }
    value
        .trim()
        .parse::<T>()
        .map(Some)
        .map_err(|_| "value must be a number".to_string())
}

fn parse_bool(value: &str, label: &str) -> Result<bool, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "on" | "true" | "yes" | "1" => Ok(true),
        "off" | "false" | "no" | "0" => Ok(false),
        _ => Err(format!("{label} must be on or off")),
    }
}

#[cfg(test)]
mod tests;
