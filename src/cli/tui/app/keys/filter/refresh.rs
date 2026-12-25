//! Preview cache refresh action.

use crate::cli::tui::app::App;

impl App {
    pub(in crate::cli::tui::app::keys) fn refresh(&mut self) {
        self.cache.refresh();
        self.status = "refreshing system data...".to_string();
    }
}
