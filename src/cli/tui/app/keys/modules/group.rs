//! Creating and renaming module groups.

use crate::cli::tui::app::App;
use crate::cli::tui::fields::{Editor, EditorTarget};
use crate::cli::tui::modules::ModuleRow;

impl App {
    pub(in crate::cli::tui::app::keys) fn create_group_from_selected(&mut self) {
        let Some(row) = self.selected_row() else {
            return;
        };
        if row.is_group() {
            self.status = "select a module to wrap in a new group".to_string();
            return;
        }
        self.start_group_editor(&row, true);
    }

    pub(in crate::cli::tui::app::keys) fn rename_selected_group(&mut self) {
        let Some(row) = self.selected_row() else {
            return;
        };
        if !row.is_group() {
            self.status = "select a group row to rename".to_string();
            return;
        }
        self.start_group_editor(&row, false);
    }

    pub(in crate::cli::tui::app::keys) fn start_group_editor(
        &mut self,
        row: &ModuleRow,
        create: bool,
    ) {
        self.editor = Some(Editor::new(
            EditorTarget::GroupTitle {
                path: row.path.clone(),
                create,
            },
            if create {
                String::new()
            } else {
                row.title.clone().unwrap_or_default()
            },
        ));
        self.status = if create {
            "new group title: enter saves, esc cancels".to_string()
        } else {
            "rename group: enter saves, esc cancels".to_string()
        };
    }
}
