use super::super::targets::LogoField;
use super::helpers::{
    bool_option_value, cycle_choice, cycle_tri_state, list_text, list_value, number_value,
    optional_string, parse_optional_list, parse_optional_number, parse_tri_state, string_value,
    tri_state,
};
use super::{ConfigDraft, Dirty};
use crate::config::Config;
use serde_json::Value;

impl ConfigDraft {
    pub(crate) fn logo_text(&self, field: LogoField) -> String {
        match field {
            LogoField::Path => self.logo_path.clone().unwrap_or_default(),
            LogoField::Ascii => self.ascii.clone().unwrap_or_default(),
            LogoField::Width => self.logo_width.map(|v| v.to_string()).unwrap_or_default(),
            LogoField::Height => self.logo_height.map(|v| v.to_string()).unwrap_or_default(),
            LogoField::Gap => self.logo_gap.map(|v| v.to_string()).unwrap_or_default(),
            LogoField::Padding => self.logo_padding.map(|v| v.to_string()).unwrap_or_default(),
            LogoField::Type => self.logo_type.clone().unwrap_or_default(),
            LogoField::KittyTransfer => self.logo_kitty_transfer.clone().unwrap_or_default(),
            LogoField::Kitty => tri_state(self.logo_kitty).to_string(),
            LogoField::Color => self.logo_color.clone().unwrap_or_default(),
            LogoField::Colors => list_text(&self.logo_colors),
        }
    }

    pub(crate) fn set_logo_text(&mut self, field: LogoField, value: &str) -> Result<(), String> {
        match field {
            LogoField::Path => self.logo_path = optional_string(value),
            LogoField::Ascii => self.ascii = optional_string(value),
            LogoField::Width => self.logo_width = parse_optional_number(value, "logo_width")?,
            LogoField::Height => self.logo_height = parse_optional_number(value, "logo_height")?,
            LogoField::Gap => self.logo_gap = parse_optional_number(value, "logo_gap")?,
            LogoField::Padding => self.logo_padding = parse_optional_number(value, "logo_padding")?,
            LogoField::Type => self.logo_type = optional_string(value),
            LogoField::KittyTransfer => self.logo_kitty_transfer = optional_string(value),
            LogoField::Kitty => self.logo_kitty = parse_tri_state(value, "logo_kitty")?,
            LogoField::Color => self.logo_color = optional_string(value),
            LogoField::Colors => self.logo_colors = parse_optional_list(value, "logo_colors")?,
        }
        self.dirty.insert(Dirty::Logo(field));
        Ok(())
    }

    pub(crate) fn cycle_logo(&mut self, field: LogoField, delta: isize) {
        match field {
            LogoField::Type => {
                self.logo_type = cycle_choice(self.logo_type.clone(), &["ascii", "image"], delta)
            }
            LogoField::KittyTransfer => {
                self.logo_kitty_transfer =
                    cycle_choice(self.logo_kitty_transfer.clone(), &["inline", "file"], delta)
            }
            LogoField::Kitty => {
                self.logo_kitty = cycle_tri_state(self.logo_kitty, delta);
            }
            _ => return,
        }
        self.dirty.insert(Dirty::Logo(field));
    }

    pub(super) fn apply_logo(&self, config: &mut Config, field: LogoField) {
        match field {
            LogoField::Path => config.logo_path = self.logo_path.clone(),
            LogoField::Ascii => config.ascii = self.ascii.clone(),
            LogoField::Width => config.logo_width = self.logo_width,
            LogoField::Height => config.logo_height = self.logo_height,
            LogoField::Gap => config.logo_gap = self.logo_gap,
            LogoField::Padding => config.logo_padding = self.logo_padding,
            LogoField::Type => config.logo_type = self.logo_type.clone(),
            LogoField::KittyTransfer => {
                config.logo_kitty_transfer = self.logo_kitty_transfer.clone()
            }
            LogoField::Kitty => config.logo_kitty = self.logo_kitty,
            LogoField::Color => config.logo_color = self.logo_color.clone(),
            LogoField::Colors => config.logo_colors = self.logo_colors.clone(),
        }
    }

    pub(super) fn logo_changed(&self, base: &Config, field: LogoField) -> bool {
        match field {
            LogoField::Path => self.logo_path != base.logo_path,
            LogoField::Ascii => self.ascii != base.ascii,
            LogoField::Width => self.logo_width != base.logo_width,
            LogoField::Height => self.logo_height != base.logo_height,
            LogoField::Gap => self.logo_gap != base.logo_gap,
            LogoField::Padding => self.logo_padding != base.logo_padding,
            LogoField::Type => self.logo_type != base.logo_type,
            LogoField::KittyTransfer => self.logo_kitty_transfer != base.logo_kitty_transfer,
            LogoField::Kitty => self.logo_kitty != base.logo_kitty,
            LogoField::Color => self.logo_color != base.logo_color,
            LogoField::Colors => self.logo_colors != base.logo_colors,
        }
    }

    pub(super) fn logo_value(&self, field: LogoField) -> Value {
        match field {
            LogoField::Path => string_value(&self.logo_path),
            LogoField::Ascii => string_value(&self.ascii),
            LogoField::Width => number_value(self.logo_width),
            LogoField::Height => number_value(self.logo_height),
            LogoField::Gap => number_value(self.logo_gap),
            LogoField::Padding => number_value(self.logo_padding),
            LogoField::Type => string_value(&self.logo_type),
            LogoField::KittyTransfer => string_value(&self.logo_kitty_transfer),
            LogoField::Kitty => bool_option_value(self.logo_kitty),
            LogoField::Color => string_value(&self.logo_color),
            LogoField::Colors => list_value(&self.logo_colors),
        }
    }
}
