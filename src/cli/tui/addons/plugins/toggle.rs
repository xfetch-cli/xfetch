use super::super::*;

impl AddonState {
    pub(crate) fn plugin_active(&self, name: &str) -> bool {
        self.info_plugins.iter().any(|plugin| plugin.plugin == name)
            || self
                .logo_animation
                .as_ref()
                .and_then(|animation| animation.plugin.as_deref())
                == Some(name)
    }

    pub(crate) fn toggle_plugin(&mut self, item: &AddonItem) {
        if self.plugin_active(&item.name) {
            self.info_plugins
                .retain(|plugin| plugin.plugin != item.name);
            if self
                .logo_animation
                .as_ref()
                .and_then(|animation| animation.plugin.as_deref())
                == Some(item.name.as_str())
            {
                self.logo_animation = None;
            }
        } else if item.kind == "logo_animation" {
            self.logo_animation = Some(LogoAnimationConfig {
                plugin: Some(item.name.clone()),
                ..LogoAnimationConfig::default()
            });
        } else {
            self.info_plugins.push(InfoPluginConfig {
                plugin: item.name.clone(),
                ..InfoPluginConfig::default()
            });
        }
    }
}
