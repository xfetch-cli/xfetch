use super::super::values::*;
use super::super::*;

impl AddonState {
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
}
