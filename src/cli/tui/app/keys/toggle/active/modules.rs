//! Toggling module rows and share visibility.

use crate::cli::tui::app::App;

impl App {
    pub(super) fn toggle_module_at(&mut self, selected: usize) {
        let Some(row) = self.modules.rows().get(selected).cloned() else {
            return;
        };
        let Some(key) = row.key else {
            self.status = "use e to rename or o to dissolve this group".to_string();
            return;
        };
        let was_enabled = self.modules.is_enabled(&key);
        self.modules.toggle(&key);
        let now_enabled = self.modules.is_enabled(&key);
        if let Some(name) = key.strip_prefix("plugin:") {
            self.sync_plugin_activation(name, now_enabled);
        } else {
            let _ = was_enabled;
        }
        let state = if now_enabled { "shown" } else { "hidden" };
        self.status = format!("{key}: {state}");
    }

    pub(super) fn toggle_share_at(&mut self, selected: usize) {
        let Some(key) = self.module_keys.get(selected).cloned() else {
            return;
        };
        self.toggle_share_key(&key);
    }
}
