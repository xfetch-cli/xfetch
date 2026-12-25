//! Module, share and resource list rows.

use super::super::super::App;
use crate::cli::share;

impl App {
    pub(in crate::cli::tui::app::menu) fn module_row_text(&self, index: usize) -> String {
        let rows = self.modules.rows();
        let Some(row) = rows.get(index) else {
            return String::new();
        };
        let indent = "  ".repeat(row.depth);
        if let Some(key) = &row.key {
            let shown = if self.modules.is_enabled(key) {
                "x"
            } else {
                " "
            };
            let badge = if key.starts_with("plugin:") {
                " [plugin]"
            } else {
                ""
            };
            format!(
                "{indent}{key:<24}{badge} [main:{shown}] [share:{}]",
                self.share_state(key)
            )
        } else {
            format!(
                "{indent}{:<24} [group]",
                row.title.as_deref().unwrap_or_default()
            )
        }
    }

    pub(in crate::cli::tui::app::menu) fn share_text(&self, key: &str) -> String {
        let shown = if self.modules.is_enabled(key) {
            "x"
        } else {
            " "
        };
        format!("{key:<24} [share:{}] [main:{shown}]", self.share_state(key))
    }

    pub(in crate::cli::tui::app::menu) fn resource_text(&self, index: usize) -> String {
        let Some(resource) = self.resources.get(index) else {
            return String::new();
        };
        let name = if resource.name.is_empty() {
            &resource.id
        } else {
            &resource.name
        };
        let lock = if resource.writable { "" } else { " [ro]" };
        format!("{name:<20} {}{lock}", resource.path)
    }

    fn share_state(&self, key: &str) -> &'static str {
        if share::is_hidden(key, &[]) {
            "default"
        } else if self
            .share_hide
            .iter()
            .any(|pattern| share::matches_hidden(key, pattern))
        {
            "hidden"
        } else {
            "show"
        }
    }
}
