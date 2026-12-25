//! Main-menu value adjustments and preview addon toggle.

use crate::cli::tui::app::App;
use crate::cli::tui::app::menu::on_off;
use crate::cli::tui::fields::{self, Field};

impl App {
    pub(in crate::cli::tui::app::keys) fn adjust_main(&mut self, delta: isize) {
        let Some(field) = fields::FIELDS.get(self.main_cursor.selected).copied() else {
            return;
        };
        match field {
            Field::Layout => {
                let index = crate::ui::LAYOUT_NAMES
                    .iter()
                    .position(|name| *name == self.layout);
                let len = crate::ui::LAYOUT_NAMES.len() as isize;
                let next = match index {
                    Some(index) => (index as isize + delta).rem_euclid(len) as usize,
                    None if delta < 0 => (len - 1) as usize,
                    None => 0,
                };
                self.layout = crate::ui::LAYOUT_NAMES[next].to_string();
                self.layout_touched = true;
                self.status = format!("layout: {}", self.layout);
            }
            Field::Theme => self.adjust_theme(delta),
            Field::ShowKeys => {
                self.show_keys = !self.show_keys;
                self.show_keys_touched = true;
                self.status = format!("show_keys: {}", on_off(self.show_keys));
            }
            Field::ShowColors => {
                self.show_colors = !self.show_colors;
                self.show_colors_touched = true;
                self.status = format!("show_colors: {}", on_off(self.show_colors));
            }
            Field::PreviewAddons => self.toggle_preview_addons(),
            Field::Modules
            | Field::Share
            | Field::Plugins
            | Field::Effects
            | Field::Extensions
            | Field::Commands
            | Field::Layers
            | Field::Logo
            | Field::CustomX
            | Field::Advanced => self.activate_main(),
        }
    }

    pub(in crate::cli::tui::app::keys) fn toggle_preview_addons(&mut self) {
        self.preview_addons = !self.preview_addons;
        self.cache.invalidate_info(false);
        self.status = if self.preview_addons {
            "preview_addons: on (info plugins may run; providers, effects and animations stay off)"
                .to_string()
        } else {
            "preview_addons: off (core-only preview)".to_string()
        };
    }
}
