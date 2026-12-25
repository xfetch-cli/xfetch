use super::super::values::*;
use super::super::*;

impl AddonState {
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
}
