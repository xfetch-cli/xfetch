use super::super::helpers::{bool_option_value, list_value, number_value, string_value};
use super::super::state::ConfigDraft;
use crate::cli::tui::fields::targets::LogoField;
use serde_json::Value;

impl ConfigDraft {
    pub(in crate::cli::tui::fields::draft) fn logo_value(&self, field: LogoField) -> Value {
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
