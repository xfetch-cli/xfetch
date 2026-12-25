use super::super::helpers::{cycle_choice, cycle_tri_state};
use super::super::state::{ConfigDraft, Dirty};
use crate::cli::tui::fields::targets::LogoField;

impl ConfigDraft {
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
}
