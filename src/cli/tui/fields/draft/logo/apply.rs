use super::super::state::ConfigDraft;
use crate::cli::tui::fields::targets::LogoField;
use crate::config::Config;

impl ConfigDraft {
    pub(in crate::cli::tui::fields::draft) fn apply_logo(
        &self,
        config: &mut Config,
        field: LogoField,
    ) {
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

    pub(in crate::cli::tui::fields::draft) fn logo_changed(
        &self,
        base: &Config,
        field: LogoField,
    ) -> bool {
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
}
