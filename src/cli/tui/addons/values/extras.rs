use super::super::*;

impl AddonState {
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
}
