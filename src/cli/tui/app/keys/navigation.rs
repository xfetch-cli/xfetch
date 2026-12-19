//! Navigation and main-menu adjustments.

use super::super::App;
use super::super::menu::{self, on_off};
use crate::cli::tui::fields::{self, Field, Menu};
use crate::config::apply_theme_to_config;

impl App {
    pub(super) fn go_back(&mut self) {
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

    pub(super) fn move_selection(&mut self, delta: isize) {
        let len = self.active_len() as isize;
        if len == 0 {
            return;
        }
        let cursor = self.cursor();
        cursor.selected = (cursor.selected as isize + delta).rem_euclid(len) as usize;
    }

    pub(super) fn activate_main(&mut self) {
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

    pub(super) fn adjust_main(&mut self, delta: isize) {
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

    fn adjust_theme(&mut self, delta: isize) {
        let mut choices: Vec<Option<String>> = vec![None];
        for name in self.theme_choices() {
            if !choices
                .iter()
                .any(|choice| choice.as_deref() == Some(&name))
            {
                choices.push(Some(name));
            }
        }
        if let Some(current) = &self.theme
            && !choices
                .iter()
                .any(|choice| choice.as_deref() == Some(current))
        {
            choices.push(Some(current.clone()));
        }
        let index = choices.iter().position(|choice| choice == &self.theme);
        let len = choices.len() as isize;
        let next = match index {
            Some(index) => (index as isize + delta).rem_euclid(len) as usize,
            None if delta < 0 => (len - 1) as usize,
            None => 0,
        };
        self.theme = choices[next].clone();
        self.theme_touched = true;
        let mut effective = self.base.clone();
        apply_theme_to_config(&mut effective, self.theme.as_deref());
        if let Some(layout) = effective.layout {
            self.layout = layout;
        } else {
            self.layout = self
                .base
                .layout
                .clone()
                .unwrap_or_else(|| "default".to_string());
        }
        self.show_colors = effective.show_colors;
        self.status = format!("theme: {}", menu::theme_label(&self.theme));
    }

    pub(super) fn toggle_preview_addons(&mut self) {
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
