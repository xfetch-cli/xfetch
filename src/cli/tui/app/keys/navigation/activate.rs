//! Main-menu option activation and menu entry.

use crate::cli::tui::app::App;
use crate::cli::tui::fields::{self, Field, Menu};

impl App {
    pub(in crate::cli::tui::app::keys) fn activate_main(&mut self) {
        let Some(field) = fields::FIELDS.get(self.main_cursor.selected).copied() else {
            return;
        };
        match field {
            Field::Modules => {
                self.menu = Menu::Modules;
                self.module_cursor.selected = 0;
                self.status = "modules: space toggles main, h toggles share".to_string();
            }
            Field::Share => {
                self.menu = Menu::Share;
                self.share_cursor.selected = 0;
                self.status = "share: space toggles share visibility".to_string();
            }
            Field::Plugins => {
                self.menu = Menu::Plugins;
                self.plugin_cursor.selected = 0;
                self.status = "plugins: space toggles activation, enter options".to_string();
            }
            Field::Effects => {
                self.menu = Menu::Effects;
                self.effect_cursor.selected = 0;
                self.status = "effects: space toggles activation, enter options".to_string();
            }
            Field::Extensions => {
                self.menu = Menu::Extensions;
                self.extension_cursor.selected = 0;
                self.status = "extensions: space activates, enter resources, e options".to_string();
            }
            Field::Commands => {
                self.menu = Menu::Commands;
                self.command_cursor.selected = 0;
                self.status = "commands: listing; enter/d runs the describe operation".to_string();
            }
            Field::Layers => {
                self.menu = Menu::Layers;
                self.layer_cursor.selected = 0;
                self.status = "layers: listing; enter/d runs the describe operation".to_string();
            }
            Field::Logo => {
                self.menu = Menu::Logo;
                self.logo_cursor.selected = 0;
                self.status = "logo: enter edits, left/right cycles choices".to_string();
            }
            Field::CustomX => {
                self.menu = Menu::CustomX;
                self.custom_cursor.selected = 0;
                self.status = "custom_x: enter edits a field".to_string();
            }
            Field::Advanced => {
                self.menu = Menu::Advanced;
                self.advanced_cursor.selected = 0;
                self.status = "advanced: enter edits or toggles".to_string();
            }
            _ => self.adjust_main(1),
        }
    }
}
