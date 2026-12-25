use super::super::helpers::{list_text, tri_state};
use super::super::state::ConfigDraft;
use crate::cli::tui::fields::targets::LogoField;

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
}
