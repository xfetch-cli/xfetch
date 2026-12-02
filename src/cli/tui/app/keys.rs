//! Keyboard handling and option activation.

use super::App;
use super::menu::on_off;
use crate::cli::share;
use crate::cli::tui::fields::{self, Field, Menu};
use crate::config::apply_theme_to_config;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::io;

impl App {
    pub(super) fn handle_key(&mut self, key: KeyEvent) -> io::Result<bool> {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return Ok(true);
        }
        match key.code {
            KeyCode::Char('q') => return Ok(true),
            KeyCode::Esc => {
                if self.menu == Menu::Main {
                    return Ok(true);
                }
                self.menu = Menu::Main;
                self.status = "options".to_string();
            }
            KeyCode::Up | KeyCode::Char('k') => self.move_selection(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_selection(1),
            KeyCode::Left => {
                if self.menu == Menu::Main {
                    self.adjust_main(-1);
                } else {
                    self.menu = Menu::Main;
                }
            }
            KeyCode::Right | KeyCode::Char(' ') | KeyCode::Enter => {
                if self.menu == Menu::Main {
                    self.activate_main();
                } else {
                    self.toggle_active();
                }
            }
            KeyCode::Char('h') => {
                if self.menu == Menu::Main {
                    self.status = "open modules or share to edit visibility".to_string();
                } else {
                    self.toggle_share_selected();
                }
            }
            KeyCode::Char('s') => self.save(),
            KeyCode::Char('r') => {
                self.cache.reset();
                self.status = "refreshing system data...".to_string();
            }
            _ => {}
        }
        Ok(false)
    }

    fn move_selection(&mut self, delta: isize) {
        let len = self.active_len() as isize;
        if len == 0 {
            return;
        }
        let cursor = self.cursor();
        cursor.selected = (cursor.selected as isize + delta).rem_euclid(len) as usize;
    }

    fn activate_main(&mut self) {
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
            _ => self.adjust_main(1),
        }
    }

    fn adjust_main(&mut self, delta: isize) {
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
                self.status = format!("layout: {}", self.layout);
            }
            Field::Theme => self.adjust_theme(delta),
            Field::ShowKeys => {
                self.show_keys = !self.show_keys;
                self.status = format!("show_keys: {}", on_off(self.show_keys));
            }
            Field::ShowColors => {
                self.show_colors = !self.show_colors;
                self.status = format!("show_colors: {}", on_off(self.show_colors));
            }
            Field::Modules | Field::Share => self.activate_main(),
        }
    }

    fn adjust_theme(&mut self, delta: isize) {
        let choices = self.theme_choices();
        if choices.is_empty() {
            self.status = "no themes installed".to_string();
            return;
        }
        let index = self
            .theme
            .as_ref()
            .and_then(|theme| choices.iter().position(|choice| choice == theme));
        let len = choices.len() as isize;
        let next = match index {
            Some(index) => (index as isize + delta).rem_euclid(len) as usize,
            None if delta < 0 => (len - 1) as usize,
            None => 0,
        };
        self.theme = Some(choices[next].clone());
        let mut effective = self.base.clone();
        apply_theme_to_config(&mut effective, self.theme.as_deref());
        if let Some(layout) = effective.layout {
            self.layout = layout;
        }
        self.show_colors = effective.show_colors;
        self.status = format!("theme: {}", choices[next]);
    }

    fn toggle_active(&mut self) {
        let selected = self.cursor().selected;
        let key = self.module_keys.get(selected).cloned();
        let Some(key) = key else {
            return;
        };
        match self.menu {
            Menu::Modules => {
                self.modules.toggle(&key);
                let state = if self.modules.is_enabled(&key) {
                    "shown"
                } else {
                    "hidden"
                };
                self.status = format!("{key}: {state}");
            }
            Menu::Share => self.toggle_share_key(&key),
            Menu::Main => {}
        }
    }

    fn toggle_share_selected(&mut self) {
        let selected = self.cursor().selected;
        let key = self.module_keys.get(selected).cloned();
        if let Some(key) = key {
            self.toggle_share_key(&key);
        }
    }

    fn toggle_share_key(&mut self, key: &str) {
        if self.share_hide.iter().any(|pattern| pattern == key) {
            self.share_hide.retain(|pattern| pattern != key);
            if share::is_hidden(key, &self.share_hide) {
                self.status = format!("{key}: still hidden by defaults/wildcards");
            } else {
                self.status = format!("{key}: visible in share mode");
            }
        } else if share::is_hidden(key, &self.share_hide) {
            self.status = format!("{key}: hidden by built-in policy or wildcard");
        } else {
            self.share_hide.push(key.to_string());
            self.status = format!("{key}: hidden in share mode");
        }
    }
}
