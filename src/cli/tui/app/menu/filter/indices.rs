//! Filtered index lists per menu.

use super::super::super::App;
use crate::cli::tui::fields::Menu;

impl App {
    pub(in crate::cli::tui::app) fn filtered_indices(&self) -> Vec<usize> {
        if !self.menu_is_filterable() || self.filter.trim().is_empty() {
            return (0..self.menu_len()).collect();
        }
        match self.menu {
            Menu::Modules => self
                .modules
                .rows()
                .iter()
                .enumerate()
                .filter(|(_, row)| self.matches_filter(row.label()))
                .map(|(index, _)| index)
                .collect(),
            Menu::Share => self
                .module_keys
                .iter()
                .enumerate()
                .filter(|(_, key)| self.matches_filter(key))
                .map(|(index, _)| index)
                .collect(),
            Menu::Plugins => self.plugin_indices(),
            Menu::Effects => self.effect_indices(),
            Menu::Extensions => self.extension_indices(),
            Menu::Commands => self.command_indices(),
            Menu::Layers => self.layer_indices(),
            Menu::Resources => self
                .resources
                .iter()
                .enumerate()
                .filter(|(_, item)| {
                    self.matches_filter(&format!("{} {} {}", item.name, item.id, item.path))
                })
                .map(|(index, _)| index)
                .collect(),
            _ => (0..self.menu_len()).collect(),
        }
    }
}
