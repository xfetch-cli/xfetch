//! Module row lookup and filtered cursor focus.

use crate::cli::tui::app::App;
use crate::cli::tui::fields::Menu;
use crate::cli::tui::modules::ModuleRow;

impl App {
    pub(in crate::cli::tui::app::keys) fn selected_row(&self) -> Option<ModuleRow> {
        let rows = self.modules.rows();
        let real = if self.menu == Menu::Modules {
            self.filtered_indices()
                .get(self.module_cursor.selected)
                .copied()?
        } else {
            self.module_cursor.selected
        };
        rows.get(real).cloned()
    }

    pub(super) fn focus_module(&mut self, key: Option<&str>) {
        let Some(key) = key else {
            return;
        };
        let rows = self.modules.rows();
        if let Some(real) = rows.iter().position(|row| row.key.as_deref() == Some(key)) {
            let indices = self.filtered_indices();
            self.module_cursor.selected = indices
                .iter()
                .position(|index| *index == real)
                .unwrap_or(real);
        }
    }
}
