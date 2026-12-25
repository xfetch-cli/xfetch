//! Escape key behavior: clear filter, leave route or request quit.

use crate::cli::tui::app::{App, ConfirmAction};
use crate::cli::tui::fields::Menu;
use std::io;

impl App {
    pub(super) fn handle_escape_key(&mut self) -> io::Result<bool> {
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
        Ok(false)
    }
}
