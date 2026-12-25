use super::super::values::*;
use super::super::*;

impl AddonState {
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
