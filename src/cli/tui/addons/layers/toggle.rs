use super::super::*;

impl AddonState {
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
}
