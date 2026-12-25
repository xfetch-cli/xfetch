//! Top-level key event flow and modifier handling.

use crate::cli::tui::app::App;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::io;

impl App {
    pub(in crate::cli::tui::app) fn handle_key(&mut self, key: KeyEvent) -> io::Result<bool> {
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
        self.handle_normal_key(key)
    }
}
