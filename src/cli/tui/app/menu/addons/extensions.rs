//! Extension list and detail rows.

use super::super::super::App;
use crate::cli::tui::fields::AddonField;

impl App {
    pub(in crate::cli::tui::app::menu) fn extension_text(&self, index: usize) -> String {
        let Some(item) = self.addons.extensions.get(index) else {
            return String::new();
        };
        let mark = if self.addons.extension_active(&item.name) {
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

    pub(in crate::cli::tui::app::menu) fn extension_detail_text(&self, index: usize) -> String {
        let Some((_, extension_index)) = self.detail_addon else {
            return String::new();
        };
        let Some(field) = AddonField::EXTENSION.get(index).copied() else {
            return String::new();
        };
        let value = self.addons.extension_option(extension_index, field);
        format!(
            "{:<14} {}",
            field.label(),
            if value.is_empty() { "(empty)" } else { &value }
        )
    }
}
