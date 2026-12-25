//! Normal-mode key routing.

use crate::cli::tui::app::App;
use crossterm::event::{KeyCode, KeyEvent};
use std::io;

impl App {
    pub(super) fn handle_normal_key(&mut self, key: KeyEvent) -> io::Result<bool> {
        match key.code {
            KeyCode::Char('q') => return self.request_quit(),
            KeyCode::Esc => return self.handle_escape_key(),
            KeyCode::Char('?') => {
                self.show_help = true;
                self.status = "help".to_string();
            }
            KeyCode::Char(':') => self.open_palette(),
            KeyCode::Char('/') => self.handle_filter_start(),
            KeyCode::Home
            | KeyCode::End
            | KeyCode::PageUp
            | KeyCode::PageDown
            | KeyCode::Up
            | KeyCode::Down
            | KeyCode::Left
            | KeyCode::Right
            | KeyCode::Char('k')
            | KeyCode::Char('j') => self.handle_motion_key(key.code),
            KeyCode::Char(' ') => self.handle_space_key(),
            KeyCode::Enter => self.handle_enter_key(),
            KeyCode::Char(ch @ ('h' | 'J' | 'K' | 'g' | 'e' | 'i' | 'o' | 'd' | 's' | 'r')) => {
                self.handle_shortcut_key(ch)
            }
            _ => {}
        }
        Ok(false)
    }

    fn handle_filter_start(&mut self) {
        if self.menu_is_filterable() {
            self.filter_edit = true;
            self.status = "type to filter; enter applies, esc clears".to_string();
        } else {
            self.status = "current menu is not filterable".to_string();
        }
    }
}
