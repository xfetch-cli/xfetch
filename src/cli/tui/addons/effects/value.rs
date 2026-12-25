use super::super::*;

impl AddonState {
    pub(crate) fn effects_value(&self) -> Option<EffectConfigList> {
        if self.effect_configs.is_empty() {
            None
        } else if self.effects_multiple || self.effect_configs.len() > 1 {
            Some(EffectConfigList::Multiple(self.effect_configs.clone()))
        } else {
            Some(EffectConfigList::Single(self.effect_configs[0].clone()))
        }
    }
}
