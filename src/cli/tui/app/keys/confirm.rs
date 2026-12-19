//! Quit and unsaved-change confirmation handling.

use super::super::{App, ConfirmAction};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::io;

impl App {
    pub(super) fn request_quit(&mut self) -> io::Result<bool> {
        if self.is_dirty() {
            self.pending_confirm = Some(ConfirmAction::Quit);
            self.status = "unsaved changes: q/y discard, esc cancel".to_string();
            Ok(false)
        } else {
            Ok(true)
        }
    }

    pub(super) fn handle_confirm(&mut self, action: ConfirmAction, key: KeyEvent) -> bool {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.pending_confirm = None;
            self.status = "cancelled".to_string();
            return false;
        }
        match key.code {
            KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Char('q') | KeyCode::Enter => {
                self.pending_confirm = None;
                match action {
                    ConfirmAction::Quit => true,
                    ConfirmAction::DiscardRoute => {
                        if let Some(snapshot) = self.route_stack.pop() {
                            self.restore(snapshot);
                        } else {
                            self.status = "no route to discard".to_string();
                        }
                        false
                    }
                }
            }
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                self.pending_confirm = None;
                self.status = "cancelled".to_string();
                false
            }
            KeyCode::Char('s') => {
                self.pending_confirm = None;
                self.save();
                false
            }
            _ => false,
        }
    }
}
