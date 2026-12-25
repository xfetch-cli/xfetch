//! Menu-based dispatch for toggling the active option.

use crate::cli::tui::app::App;
use crate::cli::tui::fields::Menu;

impl App {
    pub(in crate::cli::tui::app::keys) fn toggle_active(&mut self) {
        if self.active_len() == 0 {
            self.status = "no matches".to_string();
            return;
        }
        let selected = self.selected_real_index();
        match self.menu {
            Menu::Modules => self.toggle_module_at(selected),
            Menu::Share => self.toggle_share_at(selected),
            Menu::Plugins => self.toggle_plugin_at(selected),
            Menu::Effects => self.toggle_effect_at(selected),
            Menu::Extensions => self.toggle_extension_at(selected),
            Menu::Main
            | Menu::ModuleDetail
            | Menu::PluginDetail
            | Menu::EffectDetail
            | Menu::ExtensionDetail
            | Menu::LayerDetail
            | Menu::Commands
            | Menu::Layers
            | Menu::Resources
            | Menu::Logo
            | Menu::CustomX
            | Menu::Advanced => {}
        }
    }
}
