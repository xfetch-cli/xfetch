//! Keyboard handling and option activation.

use super::App;
use super::menu::on_off;
use crate::cli::share;
use crate::cli::tui::fields::{self, Field, Menu};
use crate::cli::tui::style::{Editor, StyleField};
use crate::config::apply_theme_to_config;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::io;

impl App {
    pub(super) fn handle_key(&mut self, key: KeyEvent) -> io::Result<bool> {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return Ok(true);
        }
        if self.editor.is_some() {
            self.handle_editor(key);
            return Ok(false);
        }
        match key.code {
            KeyCode::Char('q') => return Ok(true),
            KeyCode::Esc => {
                if self.menu == Menu::Main {
                    return Ok(true);
                }
                if self.menu == Menu::ModuleDetail {
                    self.menu = Menu::Modules;
                    self.detail_module = None;
                    self.status = "modules".to_string();
                } else if self.menu == Menu::Resources {
                    self.menu = Menu::Extensions;
                    self.resources.clear();
                    self.status = "extensions".to_string();
                } else if self.menu == Menu::Main && !self.route_stack.is_empty() {
                    let snapshot = self.route_stack.pop().expect("route stack checked");
                    self.restore(snapshot);
                } else {
                    self.menu = Menu::Main;
                    self.status = "options".to_string();
                }
            }
            KeyCode::Up | KeyCode::Char('k') => self.move_selection(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_selection(1),
            KeyCode::Left => {
                if self.menu == Menu::Main {
                    self.adjust_main(-1);
                } else if self.menu == Menu::ModuleDetail {
                    self.menu = Menu::Modules;
                    self.detail_module = None;
                } else if self.menu == Menu::Resources {
                    self.menu = Menu::Extensions;
                    self.resources.clear();
                } else {
                    self.menu = Menu::Main;
                }
            }
            KeyCode::Right | KeyCode::Char(' ') => match self.menu {
                Menu::Main => self.activate_main(),
                Menu::ModuleDetail => self.start_editor(),
                Menu::Extensions => self.open_resources(),
                Menu::Resources => self.open_resource(),
                _ => self.toggle_active(),
            },
            KeyCode::Enter => match self.menu {
                Menu::Main => self.activate_main(),
                Menu::Modules => self.open_detail(),
                Menu::ModuleDetail => self.start_editor(),
                Menu::Extensions => self.open_resources(),
                Menu::Resources => self.open_resource(),
                _ => self.toggle_active(),
            },
            KeyCode::Char('h') => {
                if matches!(self.menu, Menu::Modules | Menu::Share) {
                    self.toggle_share_selected();
                } else {
                    self.status = "open modules or share to edit visibility".to_string();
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
            Field::Plugins => {
                self.menu = Menu::Plugins;
                self.plugin_cursor.selected = 0;
                self.status = "plugins: space toggles activation".to_string();
            }
            Field::Effects => {
                self.menu = Menu::Effects;
                self.effect_cursor.selected = 0;
                self.status = "effects: space toggles activation".to_string();
            }
            Field::Extensions => {
                self.menu = Menu::Extensions;
                self.extension_cursor.selected = 0;
                self.status = "extensions: space toggles activation".to_string();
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
            Field::Modules | Field::Share | Field::Plugins | Field::Effects | Field::Extensions => {
                self.activate_main()
            }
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
        match self.menu {
            Menu::Modules => {
                let Some(key) = self.module_keys.get(selected).cloned() else {
                    return;
                };
                self.modules.toggle(&key);
                let state = if self.modules.is_enabled(&key) {
                    "shown"
                } else {
                    "hidden"
                };
                self.status = format!("{key}: {state}");
            }
            Menu::Share => {
                let Some(key) = self.module_keys.get(selected).cloned() else {
                    return;
                };
                self.toggle_share_key(&key);
            }
            Menu::Plugins => {
                let Some(item) = self.addons.plugins.get(selected).cloned() else {
                    return;
                };
                let was_active = self.plugin_is_active(&item.name);
                let module = format!("plugin:{}", item.name);
                if was_active {
                    if self.addons.plugin_active(&item.name) {
                        self.addons.toggle_plugin(&item);
                    }
                    self.modules.set_plugin(&module, false);
                } else {
                    if !self.addons.plugin_active(&item.name) {
                        self.addons.toggle_plugin(&item);
                    }
                    if item.kind != "logo_animation" {
                        self.modules.set_plugin(&module, true);
                    }
                }
                self.status = format!(
                    "plugin {}: {} (preview stays core-only)",
                    item.name,
                    if was_active { "disabled" } else { "enabled" }
                );
            }
            Menu::Effects => {
                let Some(item) = self.addons.effects.get(selected).cloned() else {
                    return;
                };
                let was_active = self.addons.effect_active(&item.name);
                self.addons.toggle_effect(&item.name);
                self.status = format!(
                    "effect {}: {}",
                    item.name,
                    if was_active { "disabled" } else { "enabled" }
                );
            }
            Menu::Extensions => {
                let Some(item) = self.addons.extensions.get(selected).cloned() else {
                    return;
                };
                let was_active = self.addons.extension_active(&item.name);
                self.addons.toggle_extension(&item.name);
                self.status = format!(
                    "extension {}: {}",
                    item.name,
                    if was_active { "disabled" } else { "enabled" }
                );
            }
            Menu::Main | Menu::ModuleDetail | Menu::Resources => {}
        }
    }

    fn open_resources(&mut self) {
        let Some(item) = self
            .addons
            .extensions
            .get(self.extension_cursor.selected)
            .cloned()
        else {
            return;
        };
        let provider = self
            .addons
            .providers
            .iter()
            .find(|provider| provider.extension == item.name)
            .cloned()
            .unwrap_or_else(|| crate::config::ConfigProviderConfig {
                extension: item.name.clone(),
                ..crate::config::ConfigProviderConfig::default()
            });
        let current = serde_json::to_value(&self.base).unwrap_or(serde_json::Value::Null);
        match crate::extensions::describe_config_provider(&provider, &current) {
            Ok(resources) if resources.is_empty() => {
                self.status = format!("{} exposes no editable resources", item.name);
            }
            Ok(resources) => {
                self.resources = resources;
                self.resource_extension = Some(item.name.clone());
                self.menu = Menu::Resources;
                self.resource_cursor.selected = 0;
                self.status = format!("{} resources: enter edits", item.name);
            }
            Err(err) => self.status = format!("describe failed: {err}"),
        }
    }

    fn open_resource(&mut self) {
        let Some(resource) = self.resources.get(self.resource_cursor.selected).cloned() else {
            return;
        };
        if !resource.writable {
            self.status = format!("{} is read-only", resource.name);
            return;
        }
        let path = crate::ui::expand_path(&resource.path);
        if !path.is_file() {
            self.status = format!("resource not found: {}", path.display());
            return;
        }
        self.route_stack.push(self.snapshot());
        self.load_context(path.clone());
        self.status = format!("editing {} · esc returns", path.display());
    }

    fn open_detail(&mut self) {
        let Some(key) = self.module_keys.get(self.module_cursor.selected).cloned() else {
            return;
        };
        self.detail_module = Some(key.clone());
        self.menu = Menu::ModuleDetail;
        self.detail_cursor.selected = 0;
        self.status = format!("style {key}: enter edits a field");
    }

    fn start_editor(&mut self) {
        let Some(module) = self.detail_module.clone() else {
            return;
        };
        let Some(field) = StyleField::ALL.get(self.detail_cursor.selected).copied() else {
            return;
        };
        let buffer = self.style.get(&module, field);
        self.editor = Some(Editor {
            module,
            field,
            buffer,
        });
        self.status = "type value: enter saves, esc cancels".to_string();
    }

    fn handle_editor(&mut self, key: KeyEvent) {
        let Some(editor) = &mut self.editor else {
            return;
        };
        match key.code {
            KeyCode::Enter => {
                let editor = self.editor.take().expect("editor checked");
                self.style.set(&editor.module, editor.field, &editor.buffer);
                self.status = format!("{}: updated", editor.field.label());
            }
            KeyCode::Esc => {
                self.editor = None;
                self.status = "edit cancelled".to_string();
            }
            KeyCode::Backspace => {
                editor.buffer.pop();
            }
            KeyCode::Char(ch) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                editor.buffer.push(ch);
            }
            _ => {}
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
