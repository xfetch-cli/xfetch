//! Cursor handling and the text of the options menu.

use super::App;
use crate::cli::share;
use crate::cli::tui::fields::{self, Cursor, Field, Menu};

impl App {
    pub(super) fn cursor(&mut self) -> &mut Cursor {
        match self.menu {
            Menu::Main => &mut self.main_cursor,
            Menu::Modules => &mut self.module_cursor,
            Menu::Share => &mut self.share_cursor,
        }
    }

    pub(super) fn active_len(&self) -> usize {
        match self.menu {
            Menu::Main => fields::FIELDS.len(),
            Menu::Modules | Menu::Share => self.module_keys.len(),
        }
    }

    pub(super) fn visible_options(&mut self, rows: usize) -> Vec<(bool, String)> {
        let rows = rows.max(1);
        let len = self.active_len();
        let menu = self.menu;
        let (selected, scroll) = {
            let cursor = self.cursor();
            if len == 0 {
                cursor.selected = 0;
                cursor.scroll = 0;
                return Vec::new();
            }
            cursor.selected = cursor.selected.min(len - 1);
            if cursor.selected < cursor.scroll {
                cursor.scroll = cursor.selected;
            } else if cursor.selected >= cursor.scroll + rows {
                cursor.scroll = cursor.selected + 1 - rows;
            }
            cursor.scroll = cursor.scroll.min(cursor.selected.saturating_sub(rows - 1));
            (cursor.selected, cursor.scroll)
        };

        (scroll..len.min(scroll + rows))
            .map(|index| {
                let text = match menu {
                    Menu::Main => self.main_text(fields::FIELDS[index]),
                    Menu::Modules => self.module_text(&self.module_keys[index]),
                    Menu::Share => self.share_text(&self.module_keys[index]),
                };
                (index == selected, text)
            })
            .collect()
    }

    fn main_text(&self, field: Field) -> String {
        let value = match field {
            Field::Layout => self.layout.clone(),
            Field::Theme => theme_label(&self.theme),
            Field::ShowKeys => on_off(self.show_keys).to_string(),
            Field::ShowColors => on_off(self.show_colors).to_string(),
            Field::Modules => {
                let shown = self
                    .module_keys
                    .iter()
                    .filter(|key| self.modules.is_enabled(key))
                    .count();
                format!("{shown}/{} shown  →", self.module_keys.len())
            }
            Field::Share => format!("{} rule(s) excl. defaults  →", self.share_hide.len()),
        };
        format!("{:<24} {value}", fields::label(field))
    }

    fn module_text(&self, key: &str) -> String {
        let shown = if self.modules.is_enabled(key) {
            "x"
        } else {
            " "
        };
        format!("{key:<24} [main:{shown}] [share:{}]", self.share_state(key))
    }

    fn share_text(&self, key: &str) -> String {
        let shown = if self.modules.is_enabled(key) {
            "x"
        } else {
            " "
        };
        format!("{key:<24} [share:{}] [main:{shown}]", self.share_state(key))
    }

    fn share_state(&self, key: &str) -> &'static str {
        if share::is_hidden(key, &[]) {
            "default"
        } else if self
            .share_hide
            .iter()
            .any(|pattern| share::matches_hidden(key, pattern))
        {
            "hidden"
        } else {
            "show"
        }
    }
}

pub(super) fn theme_label(theme: &Option<String>) -> String {
    theme.clone().unwrap_or_else(|| "(none)".to_string())
}

pub(super) fn on_off(value: bool) -> &'static str {
    if value { "on" } else { "off" }
}
