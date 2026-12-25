//! Cursor movement within the active menu.

use crate::cli::tui::app::App;

impl App {
    pub(in crate::cli::tui::app::keys) fn move_selection(&mut self, delta: isize) {
        let len = self.active_len() as isize;
        if len == 0 {
            return;
        }
        let cursor = self.cursor();
        cursor.selected = (cursor.selected as isize + delta).rem_euclid(len) as usize;
    }
}
