use super::super::values::*;
use super::super::*;

impl AddonState {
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
}
