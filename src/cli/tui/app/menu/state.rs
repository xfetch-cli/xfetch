//! Selected menu cursor, active row count and plugin activation lookups.

use super::super::App;
use crate::cli::tui::fields::{Cursor, Menu};

impl App {
    pub(in crate::cli::tui::app) fn cursor(&mut self) -> &mut Cursor {
        match self.menu {
            Menu::Main => &mut self.main_cursor,
            Menu::Modules => &mut self.module_cursor,
            Menu::Share => &mut self.share_cursor,
            Menu::Plugins => &mut self.plugin_cursor,
            Menu::PluginDetail => &mut self.detail_cursor,
            Menu::Effects => &mut self.effect_cursor,
            Menu::EffectDetail => &mut self.detail_cursor,
            Menu::Extensions => &mut self.extension_cursor,
            Menu::ExtensionDetail => &mut self.detail_cursor,
            Menu::Commands => &mut self.command_cursor,
            Menu::Layers => &mut self.layer_cursor,
            Menu::LayerDetail => &mut self.detail_cursor,
            Menu::Resources => &mut self.resource_cursor,
            Menu::ModuleDetail => &mut self.detail_cursor,
            Menu::Logo => &mut self.logo_cursor,
            Menu::CustomX => &mut self.custom_cursor,
            Menu::Advanced => &mut self.advanced_cursor,
        }
    }

    pub(in crate::cli::tui::app) fn active_len(&self) -> usize {
        self.filtered_indices().len()
    }

    pub(in crate::cli::tui::app) fn plugin_is_active(&self, name: &str) -> bool {
        self.addons.plugin_active(name) || self.modules.is_plugin_enabled(&format!("plugin:{name}"))
    }
}
