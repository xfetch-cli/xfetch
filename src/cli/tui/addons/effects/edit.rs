use super::super::values::*;
use super::super::*;

impl AddonState {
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
