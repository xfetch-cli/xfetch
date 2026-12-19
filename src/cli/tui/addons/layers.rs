use super::values::*;
use super::*;

impl AddonState {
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
}
