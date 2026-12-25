//! Effect list and detail rows.

use super::super::super::App;
use crate::cli::tui::fields::AddonField;

impl App {
    pub(in crate::cli::tui::app::menu) fn effect_text(&self, index: usize) -> String {
        let Some(item) = self.addons.effects.get(index) else {
            return String::new();
        };
        let mark = if self.addons.effect_active(&item.name) {
            "x"
        } else {
            " "
        };
        format!(
            "[{mark}] {:<20} {}",
            item.name,
            item.description.as_deref().unwrap_or("")
        )
    }

    pub(in crate::cli::tui::app::menu) fn effect_detail_text(&self, index: usize) -> String {
        let Some((_, effect_index)) = self.detail_addon else {
            return String::new();
        };
        let Some(field) = AddonField::EFFECT.get(index).copied() else {
            return String::new();
        };
        let value = self.addons.effect_option(effect_index, field);
        format!(
            "{:<14} {}",
            field.label(),
            if value.is_empty() { "(empty)" } else { &value }
        )
    }
}
