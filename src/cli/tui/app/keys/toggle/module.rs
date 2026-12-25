//! Opening module style detail views.

use crate::cli::tui::app::App;
use crate::cli::tui::fields::Menu;

impl App {
    pub(in crate::cli::tui::app::keys) fn open_module(&mut self) {
        let Some(row) = self.selected_row() else {
            return;
        };
        if row.is_group() {
            self.start_group_editor(&row, false);
            return;
        }
        let Some(key) = row.key else {
            return;
        };
        self.detail_module = Some(key.clone());
        self.menu = Menu::ModuleDetail;
        self.detail_cursor.selected = 0;
        self.status = format!("style {key}: enter edits a field");
    }
}
