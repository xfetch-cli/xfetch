//! Share visibility toggles for modules and share menu rows.

use crate::cli::share;
use crate::cli::tui::app::App;
use crate::cli::tui::fields::Menu;

impl App {
    pub(in crate::cli::tui::app::keys) fn toggle_share_selected(&mut self) {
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

    pub(in crate::cli::tui::app::keys) fn toggle_share_key(&mut self, key: &str) {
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
