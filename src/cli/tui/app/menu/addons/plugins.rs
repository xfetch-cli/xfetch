//! Plugin list and detail rows.

use super::super::super::App;

impl App {
    pub(in crate::cli::tui::app::menu) fn plugin_text(&self, index: usize) -> String {
        let Some(item) = self.addons.plugins.get(index) else {
            return String::new();
        };
        let mark = if self.plugin_is_active(&item.name) {
            "x"
        } else {
            " "
        };
        format!(
            "[{mark}] {:<20} ({}) {}",
            item.name,
            item.kind,
            item.description.as_deref().unwrap_or("")
        )
    }

    pub(in crate::cli::tui::app::menu) fn plugin_detail_text(&self, index: usize) -> String {
        let Some((_, plugin_index)) = self.detail_addon else {
            return String::new();
        };
        let fields = self.addons.plugin_fields(plugin_index);
        let Some(field) = fields.get(index).copied() else {
            return String::new();
        };
        let value = self.addons.plugin_option(plugin_index, field);
        format!(
            "{:<14} {}",
            field.label(),
            if value.is_empty() { "(empty)" } else { &value }
        )
    }
}
