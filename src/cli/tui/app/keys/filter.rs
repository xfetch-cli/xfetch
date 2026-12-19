//! Filter and palette key handling.

use super::super::App;
use super::super::menu::PaletteAction;
use crate::cli::tui::fields::Menu;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::io;

impl App {
    pub(in crate::cli::tui::app) fn handle_paste(&mut self, text: &str) {
        if let Some(editor) = &mut self.editor {
            editor.insert_str(text);
        } else if self.filter_edit {
            let cleaned: String = text.chars().filter(|ch| !ch.is_control()).collect();
            self.filter.push_str(&cleaned);
            let cursor = self.cursor();
            cursor.selected = 0;
            cursor.scroll = 0;
        } else if self.palette {
            let cleaned: String = text.chars().filter(|ch| !ch.is_control()).collect();
            self.palette_query.push_str(&cleaned);
            self.palette_cursor.selected = 0;
            self.palette_cursor.scroll = 0;
        }
    }

    pub(super) fn handle_filter_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Enter => {
                self.filter_edit = false;
                self.status = if self.filter.is_empty() {
                    "filter cleared".to_string()
                } else {
                    format!("filter: {}", self.filter)
                };
            }
            KeyCode::Esc => {
                self.filter.clear();
                self.filter_edit = false;
                self.cursor().selected = 0;
                self.cursor().scroll = 0;
                self.status = "filter cleared".to_string();
            }
            KeyCode::Backspace => {
                self.filter.pop();
                self.cursor().selected = 0;
                self.cursor().scroll = 0;
            }
            KeyCode::Up => {
                self.filter_edit = false;
                self.move_selection(-1);
            }
            KeyCode::Down => {
                self.filter_edit = false;
                self.move_selection(1);
            }
            KeyCode::Char(ch)
                if !key.modifiers.contains(KeyModifiers::CONTROL)
                    && !key.modifiers.contains(KeyModifiers::ALT)
                    && !ch.is_control() =>
            {
                self.filter.push(ch);
                self.cursor().selected = 0;
                self.cursor().scroll = 0;
            }
            _ => {}
        }
    }

    pub(super) fn open_palette(&mut self) {
        self.palette = true;
        self.palette_query.clear();
        self.palette_cursor = Default::default();
        self.status = "command palette: type to filter, enter runs, esc cancels".to_string();
    }

    pub(super) fn handle_palette_key(&mut self, key: KeyEvent) -> io::Result<bool> {
        match key.code {
            KeyCode::Esc => {
                self.palette = false;
                self.palette_query.clear();
                self.status = "palette closed".to_string();
            }
            KeyCode::Backspace => {
                self.palette_query.pop();
                self.palette_cursor.selected = 0;
                self.palette_cursor.scroll = 0;
            }
            KeyCode::Up => {
                let len = self.palette_actions().len();
                if len > 0 {
                    self.palette_cursor.selected = (self.palette_cursor.selected + len - 1) % len;
                }
            }
            KeyCode::Down => {
                let len = self.palette_actions().len();
                if len > 0 {
                    self.palette_cursor.selected = (self.palette_cursor.selected + 1) % len;
                }
            }
            KeyCode::Enter => {
                let actions = self.palette_actions();
                let selected = actions
                    .get(self.palette_cursor.selected)
                    .map(|(action, _)| *action);
                self.palette = false;
                self.palette_query.clear();
                if let Some(action) = selected {
                    return self.run_palette_action(action);
                }
            }
            KeyCode::Char(ch)
                if !key.modifiers.contains(KeyModifiers::CONTROL)
                    && !key.modifiers.contains(KeyModifiers::ALT)
                    && !ch.is_control() =>
            {
                self.palette_query.push(ch);
                self.palette_cursor.selected = 0;
                self.palette_cursor.scroll = 0;
            }
            _ => {}
        }
        Ok(false)
    }

    fn run_palette_action(&mut self, action: PaletteAction) -> io::Result<bool> {
        match action {
            PaletteAction::Save => self.save(),
            PaletteAction::Refresh => self.refresh(),
            PaletteAction::TogglePreviewAddons => self.toggle_preview_addons(),
            PaletteAction::Open(menu) => self.open_menu(menu),
            PaletteAction::Logo => self.open_menu(Menu::Logo),
            PaletteAction::CustomX => self.open_menu(Menu::CustomX),
            PaletteAction::Advanced => self.open_menu(Menu::Advanced),
            PaletteAction::Help => self.show_help = true,
            PaletteAction::Quit => return self.request_quit(),
        }
        Ok(false)
    }

    fn open_menu(&mut self, menu: Menu) {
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

    pub(super) fn refresh(&mut self) {
        self.cache.refresh();
        self.status = "refreshing system data...".to_string();
    }
}
