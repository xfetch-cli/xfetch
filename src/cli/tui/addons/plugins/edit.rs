use super::super::values::*;
use super::super::*;

impl AddonState {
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
}
