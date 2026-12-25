//! Space and enter activation routing.

use crate::cli::tui::app::App;
use crate::cli::tui::fields::{AddonTarget, Menu};

impl App {
    pub(super) fn handle_space_key(&mut self) {
        match self.menu {
            Menu::Main => self.activate_main(),
            Menu::ModuleDetail => self.start_editor(),
            Menu::Extensions => self.open_resources(),
            Menu::Resources => self.open_resource(),
            Menu::PluginDetail
            | Menu::EffectDetail
            | Menu::ExtensionDetail
            | Menu::LayerDetail
            | Menu::Logo
            | Menu::CustomX
            | Menu::Advanced => self.activate_detail(),
            Menu::Commands => self.describe_command(),
            Menu::Layers => self.open_addon_detail(AddonTarget::Layer),
            _ => self.toggle_active(),
        }
    }

    pub(super) fn handle_enter_key(&mut self) {
        match self.menu {
            Menu::Main => self.activate_main(),
            Menu::Modules => self.open_module(),
            Menu::ModuleDetail => self.start_editor(),
            Menu::Plugins => self.open_addon_detail(AddonTarget::Plugin),
            Menu::Effects => self.open_addon_detail(AddonTarget::Effect),
            Menu::Extensions => self.open_resources(),
            Menu::Commands => self.describe_command(),
            Menu::Layers => self.open_addon_detail(AddonTarget::Layer),
            Menu::Resources => self.open_resource(),
            Menu::PluginDetail
            | Menu::EffectDetail
            | Menu::ExtensionDetail
            | Menu::LayerDetail
            | Menu::Logo
            | Menu::CustomX
            | Menu::Advanced => self.activate_detail(),
            Menu::Share => self.toggle_active(),
        }
    }
}
