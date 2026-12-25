//! Filter eligibility and query matching.

use super::super::super::App;
use crate::cli::tui::fields::Menu;

impl App {
    pub(in crate::cli::tui::app) fn menu_is_filterable(&self) -> bool {
        matches!(
            self.menu,
            Menu::Modules
                | Menu::Share
                | Menu::Plugins
                | Menu::Effects
                | Menu::Extensions
                | Menu::Commands
                | Menu::Layers
                | Menu::Resources
        )
    }

    pub(super) fn matches_filter(&self, haystack: &str) -> bool {
        let query = self.filter.trim().to_ascii_lowercase();
        query.is_empty() || haystack.to_ascii_lowercase().contains(&query)
    }
}
