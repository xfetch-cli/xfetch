use super::values::*;
use super::*;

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

    pub(crate) fn set_plugin_option(
        &mut self,
        index: usize,
        field: AddonField,
        value: &str,
    ) -> Result<(), String> {
        let Some(item) = self.plugins.get(index).cloned() else {
            return Err("plugin no longer exists".to_string());
        };
        if item.kind == "logo_animation" {
            match field {
                AddonField::Style => {
                    let parsed = optional_string(value);
                    self.ensure_logo_animation(&item.name).style = parsed;
                }
                AddonField::DurationMs => {
                    let parsed = parse_number_option(value)?;
                    self.ensure_logo_animation(&item.name).duration_ms = parsed;
                }
                AddonField::Fps => {
                    let parsed = parse_number_option(value)?;
                    self.ensure_logo_animation(&item.name).fps = parsed;
                }
                AddonField::Loop => {
                    let parsed = parse_bool(value, "loop")?;
                    self.ensure_logo_animation(&item.name).loop_enabled = Some(parsed);
                }
                AddonField::TimeoutSecs => {
                    let parsed = parse_number_option(value)?;
                    self.ensure_logo_animation(&item.name).timeout_secs = parsed;
                }
                AddonField::FramesPath => {
                    let parsed = parse_frame_path(value)?;
                    self.ensure_logo_animation(&item.name).frames_path = parsed;
                }
                AddonField::Args => {
                    return Err("args is not a logo animation option".to_string());
                }
            }
            return Ok(());
        }
        match field {
            AddonField::Args => {
                let parsed = parse_json_option(value)?;
                self.ensure_info_plugin(&item.name).args = parsed;
            }
            AddonField::TimeoutSecs => {
                let parsed = parse_number_option(value)?;
                self.ensure_info_plugin(&item.name).timeout_secs = parsed;
            }
            _ => return Err(format!("{} is not an info plugin option", field.label())),
        }
        Ok(())
    }

    pub(crate) fn toggle_plugin_option(
        &mut self,
        index: usize,
        field: AddonField,
    ) -> Result<(), String> {
        let Some(item) = self.plugins.get(index).cloned() else {
            return Err("plugin no longer exists".to_string());
        };
        if item.kind != "logo_animation" || field != AddonField::Loop {
            return Err(format!("{} is not a toggle", field.label()));
        }
        let config = self.ensure_logo_animation(&item.name);
        config.loop_enabled = Some(!config.loop_enabled.unwrap_or(false));
        Ok(())
    }

    fn ensure_info_plugin(&mut self, name: &str) -> &mut InfoPluginConfig {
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

    fn ensure_logo_animation(&mut self, name: &str) -> &mut LogoAnimationConfig {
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
