use super::super::*;

impl AddonState {
    pub(super) fn ensure_info_plugin(&mut self, name: &str) -> &mut InfoPluginConfig {
        if let Some(index) = self
            .info_plugins
            .iter()
            .position(|plugin| plugin.plugin == name)
        {
            return &mut self.info_plugins[index];
        }
        self.info_plugins.push(InfoPluginConfig {
            plugin: name.to_string(),
            ..InfoPluginConfig::default()
        });
        self.info_plugins.last_mut().expect("just pushed")
    }

    pub(super) fn ensure_logo_animation(&mut self, name: &str) -> &mut LogoAnimationConfig {
        let matches = self
            .logo_animation
            .as_ref()
            .and_then(|animation| animation.plugin.as_deref())
            == Some(name);
        if !matches {
            self.logo_animation = Some(LogoAnimationConfig {
                plugin: Some(name.to_string()),
                ..LogoAnimationConfig::default()
            });
        }
        self.logo_animation.as_mut().expect("just ensured")
    }
}
