//! Returning to the parent menu.

use crate::cli::tui::app::App;
use crate::cli::tui::fields::Menu;

impl App {
    pub(in crate::cli::tui::app::keys) fn go_back(&mut self) {
        match self.menu {
            Menu::ModuleDetail => {
                self.menu = Menu::Modules;
                self.detail_module = None;
                self.status = "modules".to_string();
            }
            Menu::PluginDetail => {
                self.menu = Menu::Plugins;
                self.detail_addon = None;
                self.status = "plugins".to_string();
            }
            Menu::EffectDetail => {
                self.menu = Menu::Effects;
                self.detail_addon = None;
                self.status = "effects".to_string();
            }
            Menu::ExtensionDetail => {
                self.menu = Menu::Extensions;
                self.detail_addon = None;
                self.status = "extensions".to_string();
            }
            Menu::LayerDetail => {
                self.menu = Menu::Layers;
                self.detail_addon = None;
                self.status = "layers".to_string();
            }
            Menu::Resources => {
                self.menu = Menu::Extensions;
                self.resources.clear();
                self.status = "extensions".to_string();
            }
            _ => {
                self.menu = Menu::Main;
                self.status = "options".to_string();
            }
        }
    }
}
