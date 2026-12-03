//! Cursor handling and the text of the options menu.

use super::App;
use crate::cli::share;
use crate::cli::tui::fields::{self, Cursor, Field, Menu};
use crate::cli::tui::style::StyleField;

impl App {
    pub(super) fn cursor(&mut self) -> &mut Cursor {
        match self.menu {
            Menu::Main => &mut self.main_cursor,
            Menu::Modules => &mut self.module_cursor,
            Menu::Share => &mut self.share_cursor,
            Menu::Plugins => &mut self.plugin_cursor,
            Menu::Effects => &mut self.effect_cursor,
            Menu::Extensions => &mut self.extension_cursor,
            Menu::Resources => &mut self.resource_cursor,
            Menu::ModuleDetail => &mut self.detail_cursor,
        }
    }

    pub(super) fn active_len(&self) -> usize {
        match self.menu {
            Menu::Main => fields::FIELDS.len(),
            Menu::Modules | Menu::Share => self.module_keys.len(),
            Menu::Plugins => self.addons.plugins.len(),
            Menu::Effects => self.addons.effects.len(),
            Menu::Extensions => self.addons.extensions.len(),
            Menu::Resources => self.resources.len(),
            Menu::ModuleDetail => StyleField::ALL.len(),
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
                    Menu::Plugins => self.plugin_text(index),
                    Menu::Effects => self.effect_text(index),
                    Menu::Extensions => self.extension_text(index),
                    Menu::Resources => self.resource_text(index),
                    Menu::ModuleDetail => self.detail_text(StyleField::ALL[index]),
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
            Field::Plugins => {
                let active = self
                    .addons
                    .plugins
                    .iter()
                    .filter(|item| self.plugin_is_active(&item.name))
                    .count();
                format!("{active}/{} active  →", self.addons.plugins.len())
            }
            Field::Effects => {
                let active = self
                    .addons
                    .effects
                    .iter()
                    .filter(|item| self.addons.effect_active(&item.name))
                    .count();
                format!("{active}/{} active  →", self.addons.effects.len())
            }
            Field::Extensions => {
                let active = self
                    .addons
                    .extensions
                    .iter()
                    .filter(|item| self.addons.extension_active(&item.name))
                    .count();
                format!("{active}/{} active  →", self.addons.extensions.len())
            }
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

    fn resource_text(&self, index: usize) -> String {
        let Some(resource) = self.resources.get(index) else {
            return String::new();
        };
        let name = if resource.name.is_empty() {
            &resource.id
        } else {
            &resource.name
        };
        let lock = if resource.writable { "" } else { " [ro]" };
        format!("{name:<20} {}{lock}", resource.path)
    }

    fn plugin_text(&self, index: usize) -> String {
        let Some(item) = self.addons.plugins.get(index) else {
            return String::new();
        };
        let mark = if self.plugin_is_active(&item.name) {
            "x"
        } else {
            " "
        };
        format!("[{mark}] {:<20} ({})", item.name, item.kind)
    }

    fn effect_text(&self, index: usize) -> String {
        let Some(item) = self.addons.effects.get(index) else {
            return String::new();
        };
        let mark = if self.addons.effect_active(&item.name) {
            "x"
        } else {
            " "
        };
        format!("[{mark}] {}", item.name)
    }

    fn extension_text(&self, index: usize) -> String {
        let Some(item) = self.addons.extensions.get(index) else {
            return String::new();
        };
        let mark = if self.addons.extension_active(&item.name) {
            "x"
        } else {
            " "
        };
        format!("[{mark}] {}", item.name)
    }

    fn detail_text(&self, field: StyleField) -> String {
        let Some(module) = &self.detail_module else {
            return String::new();
        };
        let value = self.style.get(module, field);
        format!(
            "{:<10} {}",
            field.label(),
            if value.is_empty() { "(empty)" } else { &value }
        )
    }

    pub(super) fn plugin_is_active(&self, name: &str) -> bool {
        self.addons.plugin_active(name) || self.modules.is_plugin_enabled(&format!("plugin:{name}"))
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
