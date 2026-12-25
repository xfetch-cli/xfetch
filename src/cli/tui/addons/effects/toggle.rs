use super::super::*;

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
}
