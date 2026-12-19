use super::values::*;
use super::*;

impl AddonState {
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

    pub(crate) fn effects_value(&self) -> Option<EffectConfigList> {
        if self.effect_configs.is_empty() {
            None
        } else if self.effects_multiple || self.effect_configs.len() > 1 {
            Some(EffectConfigList::Multiple(self.effect_configs.clone()))
        } else {
            Some(EffectConfigList::Single(self.effect_configs[0].clone()))
        }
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
}
