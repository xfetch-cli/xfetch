//! Module reordering, indenting and outdenting.

use crate::cli::tui::app::App;

impl App {
    pub(in crate::cli::tui::app::keys) fn move_module(&mut self, delta: isize) {
        let Some(row) = self.selected_row() else {
            return;
        };
        let moved = if delta < 0 {
            self.modules.move_up(&row.path)
        } else {
            self.modules.move_down(&row.path)
        };
        if !moved {
            self.status = "cannot move further".to_string();
            return;
        }
        self.module_keys = self.modules.field_keys(&self.share_hide);
        let len = self.modules.rows().len();
        self.module_cursor.selected = (self.module_cursor.selected as isize + delta)
            .clamp(0, len.saturating_sub(1) as isize)
            as usize;
        self.status = format!("{}: moved", row.label());
    }

    pub(in crate::cli::tui::app::keys) fn indent_selected(&mut self) {
        let Some(row) = self.selected_row() else {
            return;
        };
        if row.is_group() {
            self.status = "select a module to move into the previous group".to_string();
            return;
        }
        if !self.modules.indent(&row.path) {
            self.status = "no previous group at this level".to_string();
            return;
        }
        self.module_keys = self.modules.field_keys(&self.share_hide);
        self.focus_module(row.key.as_deref());
        self.status = format!("{}: moved into previous group", row.label());
    }

    pub(in crate::cli::tui::app::keys) fn outdent_or_dissolve_selected(&mut self) {
        let Some(row) = self.selected_row() else {
            return;
        };
        let changed = if row.is_group() {
            self.modules.dissolve_group(&row.path)
        } else {
            self.modules.outdent(&row.path)
        };
        if !changed {
            self.status = "cannot move out of the current group".to_string();
            return;
        }
        self.module_keys = self.modules.field_keys(&self.share_hide);
        self.focus_module(row.key.as_deref());
        self.status = if row.is_group() {
            "group dissolved".to_string()
        } else {
            format!("{}: moved out of group", row.label())
        };
    }
}
