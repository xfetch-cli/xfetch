//! Filter input key handling.

use crate::cli::tui::app::App;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

impl App {
    pub(in crate::cli::tui::app::keys) fn handle_filter_key(&mut self, key: KeyEvent) {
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
}
