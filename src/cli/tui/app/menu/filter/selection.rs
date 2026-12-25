//! Selection index mapping from filtered rows to real menu entries.

use super::super::super::App;
use crate::cli::tui::fields::Menu;

impl App {
    fn cursor_selected(&self) -> usize {
        match self.menu {
            Menu::Main => self.main_cursor.selected,
            Menu::Modules => self.module_cursor.selected,
            Menu::Share => self.share_cursor.selected,
            Menu::Plugins => self.plugin_cursor.selected,
            Menu::PluginDetail => self.detail_cursor.selected,
            Menu::Effects => self.effect_cursor.selected,
            Menu::EffectDetail => self.detail_cursor.selected,
            Menu::Extensions => self.extension_cursor.selected,
            Menu::ExtensionDetail => self.detail_cursor.selected,
            Menu::Commands => self.command_cursor.selected,
            Menu::Layers => self.layer_cursor.selected,
            Menu::LayerDetail => self.detail_cursor.selected,
            Menu::Resources => self.resource_cursor.selected,
            Menu::ModuleDetail => self.detail_cursor.selected,
            Menu::Logo => self.logo_cursor.selected,
            Menu::CustomX => self.custom_cursor.selected,
            Menu::Advanced => self.advanced_cursor.selected,
        }
    }

    pub(in crate::cli::tui::app) fn selected_real_index(&self) -> usize {
        let indices = self.filtered_indices();
        indices
            .get(self.cursor_selected())
            .copied()
            .unwrap_or_else(|| {
                self.cursor_selected()
                    .min(self.menu_len().saturating_sub(1))
            })
    }
}
