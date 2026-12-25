use super::super::*;

impl AddonState {
    pub(crate) fn layer_config(&self, name: &str) -> Option<&LayerConfig> {
        self.layer_configs.iter().find(|layer| layer.layer == name)
    }

    pub(crate) fn layer_hooks(&self, name: &str) -> Vec<LayerHook> {
        self.layer_config(name)
            .map(|layer| layer.hooks.clone())
            .unwrap_or_default()
    }
}
