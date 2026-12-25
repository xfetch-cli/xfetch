use super::super::helpers::{
    optional_string, parse_optional_list, parse_optional_number, parse_tri_state,
};
use super::super::state::{ConfigDraft, Dirty};
use crate::cli::tui::fields::targets::LogoField;

impl ConfigDraft {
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
}
