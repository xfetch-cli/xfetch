//! Command palette input and palette action execution.

use crate::cli::tui::app::App;
use crate::cli::tui::app::menu::PaletteAction;
use crate::cli::tui::fields::Menu;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::io;

impl App {
    pub(in crate::cli::tui::app::keys) fn open_palette(&mut self) {
        self.palette = true;
        self.palette_query.clear();
        self.palette_cursor = Default::default();
        self.status = "command palette: type to filter, enter runs, esc cancels".to_string();
    }

    pub(in crate::cli::tui::app::keys) fn handle_palette_key(
        &mut self,
        key: KeyEvent,
    ) -> io::Result<bool> {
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
}
