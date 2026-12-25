//! Opening menus and resetting their cursors from the palette.

use crate::cli::tui::app::App;
use crate::cli::tui::fields::Menu;

impl App {
    pub(super) fn open_menu(&mut self, menu: Menu) {
        self.menu = menu;
        self.filter.clear();
        self.filter_edit = false;
        self.reset_menu_cursor(menu);
        self.status = menu.title().to_string();
    }

    fn reset_menu_cursor(&mut self, menu: Menu) {
        match menu {
            Menu::Main => self.main_cursor = Default::default(),
            Menu::Modules => self.module_cursor = Default::default(),
            Menu::Share => self.share_cursor = Default::default(),
            Menu::Plugins => self.plugin_cursor = Default::default(),
            Menu::Effects => self.effect_cursor = Default::default(),
            Menu::Extensions => self.extension_cursor = Default::default(),
            Menu::Commands => self.command_cursor = Default::default(),
            Menu::Layers => self.layer_cursor = Default::default(),
            Menu::LayerDetail
            | Menu::PluginDetail
            | Menu::EffectDetail
            | Menu::ExtensionDetail
            | Menu::ModuleDetail => self.detail_cursor = Default::default(),
            Menu::Resources => self.resource_cursor = Default::default(),
            Menu::Logo => self.logo_cursor = Default::default(),
            Menu::CustomX => self.custom_cursor = Default::default(),
            Menu::Advanced => self.advanced_cursor = Default::default(),
        }
    }
}
