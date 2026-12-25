//! Movement and horizontal adjustment key handling.

use crate::cli::tui::app::App;
use crate::cli::tui::fields::Menu;
use crossterm::event::KeyCode;

impl App {
    pub(super) fn handle_motion_key(&mut self, code: KeyCode) {
        match code {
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
            _ => {}
        }
    }
}
