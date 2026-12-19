//! Module row selection, grouping, reordering and share toggles.

use super::super::App;
use crate::cli::share;
use crate::cli::tui::fields::{Editor, EditorTarget, Menu};
use crate::cli::tui::modules::ModuleRow;

impl App {
    pub(super) fn selected_row(&self) -> Option<ModuleRow> {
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

    pub(super) fn move_module(&mut self, delta: isize) {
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

    pub(super) fn create_group_from_selected(&mut self) {
        let Some(row) = self.selected_row() else {
            return;
        };
        if row.is_group() {
            self.status = "select a module to wrap in a new group".to_string();
            return;
        }
        self.start_group_editor(&row, true);
    }

    pub(super) fn rename_selected_group(&mut self) {
        let Some(row) = self.selected_row() else {
            return;
        };
        if !row.is_group() {
            self.status = "select a group row to rename".to_string();
            return;
        }
        self.start_group_editor(&row, false);
    }

    pub(super) fn start_group_editor(&mut self, row: &ModuleRow, create: bool) {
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

    pub(super) fn indent_selected(&mut self) {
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

    pub(super) fn outdent_or_dissolve_selected(&mut self) {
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

    fn focus_module(&mut self, key: Option<&str>) {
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

    pub(super) fn toggle_share_selected(&mut self) {
        let key = if self.menu == Menu::Modules {
            self.selected_row().and_then(|row| row.key)
        } else if self.active_len() == 0 {
            None
        } else {
            let selected = self.selected_real_index();
            self.module_keys.get(selected).cloned()
        };
        if let Some(key) = key {
            self.toggle_share_key(&key);
        }
    }

    pub(super) fn toggle_share_key(&mut self, key: &str) {
        if self.share_hide.iter().any(|pattern| pattern == key) {
            self.share_hide.retain(|pattern| pattern != key);
            if share::is_hidden(key, &self.share_hide) {
                self.status = format!("{key}: still hidden by defaults/wildcards");
            } else {
                self.status = format!("{key}: visible in share mode");
            }
        } else if share::is_hidden(key, &self.share_hide) {
            self.status = format!("{key}: hidden by built-in policy or wildcard");
        } else {
            self.share_hide.push(key.to_string());
            self.status = format!("{key}: hidden in share mode");
        }
    }
}
