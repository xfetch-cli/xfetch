//! Keyboard handling and option activation.

mod confirm;
mod describe;
mod editor;
mod filter;
mod modules;
mod navigation;
mod toggle;

use super::{App, ConfirmAction};
use crate::cli::tui::fields::{AddonTarget, Menu};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::io;

impl App {
    pub(super) fn handle_key(&mut self, key: KeyEvent) -> io::Result<bool> {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        if let Some(action) = self.pending_confirm {
            return Ok(self.handle_confirm(action, key));
        }
        if self.editor.is_some() {
            if ctrl && key.code == KeyCode::Char('c') {
                self.status = "finish or cancel the current edit first (enter/esc)".to_string();
                return Ok(false);
            }
            self.handle_editor(key);
            return Ok(false);
        }
        if ctrl && key.code == KeyCode::Char('c') {
            return self.request_quit();
        }
        if self.show_help {
            if matches!(
                key.code,
                KeyCode::Char('?') | KeyCode::Esc | KeyCode::Char('q') | KeyCode::Enter
            ) {
                self.show_help = false;
                self.status = "help closed".to_string();
            }
            return Ok(false);
        }
        if self.palette {
            return self.handle_palette_key(key);
        }
        if self.filter_edit {
            self.handle_filter_key(key);
            return Ok(false);
        }
        if ctrl {
            match key.code {
                KeyCode::Char('p') => self.open_palette(),
                KeyCode::Char('s') => self.save(),
                KeyCode::Char('r') => self.refresh(),
                _ => {}
            }
            return Ok(false);
        }
        if alt {
            return Ok(false);
        }
        match key.code {
            KeyCode::Char('q') => return self.request_quit(),
            KeyCode::Esc => {
                if !self.filter.is_empty() {
                    self.filter.clear();
                    self.cursor().selected = 0;
                    self.cursor().scroll = 0;
                    self.status = "filter cleared".to_string();
                } else if self.menu == Menu::Main {
                    if let Some(snapshot) = self.route_stack.pop() {
                        if self.is_dirty() {
                            self.route_stack.push(snapshot);
                            self.pending_confirm = Some(ConfirmAction::DiscardRoute);
                            self.status =
                                "unsaved changes in this config: y discard, esc cancel".to_string();
                        } else {
                            self.restore(snapshot);
                        }
                    } else if self.is_dirty() {
                        self.pending_confirm = Some(ConfirmAction::Quit);
                        self.status = "unsaved changes: q/y discard, esc cancel".to_string();
                    } else {
                        return Ok(true);
                    }
                } else {
                    self.go_back();
                }
            }
            KeyCode::Char('?') => {
                self.show_help = true;
                self.status = "help".to_string();
            }
            KeyCode::Char(':') => self.open_palette(),
            KeyCode::Char('/') => {
                if self.menu_is_filterable() {
                    self.filter_edit = true;
                    self.status = "type to filter; enter applies, esc clears".to_string();
                } else {
                    self.status = "current menu is not filterable".to_string();
                }
            }
            KeyCode::Home => {
                let cursor = self.cursor();
                cursor.selected = 0;
                cursor.scroll = 0;
            }
            KeyCode::End => {
                let len = self.active_len();
                let cursor = self.cursor();
                cursor.selected = len.saturating_sub(1);
            }
            KeyCode::PageUp => self.move_selection(-10),
            KeyCode::PageDown => self.move_selection(10),
            KeyCode::Up | KeyCode::Char('k') => self.move_selection(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_selection(1),
            KeyCode::Left => {
                if self.menu == Menu::Main {
                    self.adjust_main(-1);
                } else if matches!(
                    self.menu,
                    Menu::PluginDetail
                        | Menu::EffectDetail
                        | Menu::ExtensionDetail
                        | Menu::LayerDetail
                        | Menu::Logo
                        | Menu::Advanced
                ) {
                    self.adjust_detail(-1);
                } else {
                    self.go_back();
                }
            }
            KeyCode::Right => {
                if self.menu == Menu::Main {
                    self.adjust_main(1);
                } else if matches!(
                    self.menu,
                    Menu::PluginDetail
                        | Menu::EffectDetail
                        | Menu::ExtensionDetail
                        | Menu::LayerDetail
                        | Menu::Logo
                        | Menu::Advanced
                ) {
                    self.adjust_detail(1);
                } else if self.menu == Menu::ModuleDetail {
                    self.start_editor();
                } else {
                    self.toggle_active();
                }
            }
            KeyCode::Char(' ') => match self.menu {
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
            },
            KeyCode::Enter => match self.menu {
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
            },
            KeyCode::Char('h') => {
                if matches!(self.menu, Menu::Modules | Menu::Share) {
                    self.toggle_share_selected();
                } else {
                    self.status = "open modules or share to edit visibility".to_string();
                }
            }
            KeyCode::Char('J') => {
                if self.menu == Menu::Modules {
                    self.move_module(1);
                }
            }
            KeyCode::Char('K') => {
                if self.menu == Menu::Modules {
                    self.move_module(-1);
                }
            }
            KeyCode::Char('g') => {
                if self.menu == Menu::Modules {
                    self.create_group_from_selected();
                }
            }
            KeyCode::Char('e') => match self.menu {
                Menu::Modules => self.rename_selected_group(),
                Menu::Extensions => self.open_addon_detail(AddonTarget::Extension),
                _ => {}
            },
            KeyCode::Char('i') => {
                if self.menu == Menu::Modules {
                    self.indent_selected();
                }
            }
            KeyCode::Char('o') => {
                if self.menu == Menu::Modules {
                    self.outdent_or_dissolve_selected();
                }
            }
            KeyCode::Char('d') => {
                if self.menu == Menu::Commands {
                    self.describe_command();
                } else if self.menu == Menu::Layers {
                    self.describe_layer();
                }
            }
            KeyCode::Char('s') => self.save(),
            KeyCode::Char('r') => self.refresh(),
            _ => {}
        }
        Ok(false)
    }
}
