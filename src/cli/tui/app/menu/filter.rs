//! Menu filtering, length and index mapping.

use super::super::App;
use crate::cli::tui::fields::{
    self, AddonField, AdvancedField, CustomXField, LayerField, LogoField, Menu,
};
use crate::cli::tui::style::StyleField;

impl App {
    fn cursor_selected(&self) -> usize {
        match self.menu {
            Menu::Main => self.main_cursor.selected,
            Menu::Modules => self.module_cursor.selected,
            Menu::Share => self.share_cursor.selected,
            Menu::Plugins => self.plugin_cursor.selected,
            Menu::PluginDetail => self.detail_cursor.selected,
            Menu::Effects => self.effect_cursor.selected,
            Menu::EffectDetail => self.detail_cursor.selected,
            Menu::Extensions => self.extension_cursor.selected,
            Menu::ExtensionDetail => self.detail_cursor.selected,
            Menu::Commands => self.command_cursor.selected,
            Menu::Layers => self.layer_cursor.selected,
            Menu::LayerDetail => self.detail_cursor.selected,
            Menu::Resources => self.resource_cursor.selected,
            Menu::ModuleDetail => self.detail_cursor.selected,
            Menu::Logo => self.logo_cursor.selected,
            Menu::CustomX => self.custom_cursor.selected,
            Menu::Advanced => self.advanced_cursor.selected,
        }
    }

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

    fn matches_filter(&self, haystack: &str) -> bool {
        let query = self.filter.trim().to_ascii_lowercase();
        query.is_empty() || haystack.to_ascii_lowercase().contains(&query)
    }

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
            Menu::Plugins => self
                .addons
                .plugins
                .iter()
                .enumerate()
                .filter(|(_, item)| {
                    self.matches_filter(&format!(
                        "{} {} {}",
                        item.name,
                        item.kind,
                        item.description.as_deref().unwrap_or("")
                    ))
                })
                .map(|(index, _)| index)
                .collect(),
            Menu::Effects => self
                .addons
                .effects
                .iter()
                .enumerate()
                .filter(|(_, item)| {
                    self.matches_filter(&format!(
                        "{} {}",
                        item.name,
                        item.description.as_deref().unwrap_or("")
                    ))
                })
                .map(|(index, _)| index)
                .collect(),
            Menu::Extensions => self
                .addons
                .extensions
                .iter()
                .enumerate()
                .filter(|(_, item)| {
                    self.matches_filter(&format!(
                        "{} {}",
                        item.name,
                        item.description.as_deref().unwrap_or("")
                    ))
                })
                .map(|(index, _)| index)
                .collect(),
            Menu::Commands => self
                .addons
                .commands
                .iter()
                .enumerate()
                .filter(|(_, item)| {
                    self.matches_filter(&format!(
                        "{} {}",
                        item.name,
                        item.description.as_deref().unwrap_or("")
                    ))
                })
                .map(|(index, _)| index)
                .collect(),
            Menu::Layers => self
                .addons
                .layers
                .iter()
                .enumerate()
                .filter(|(_, item)| {
                    self.matches_filter(&format!(
                        "{} {}",
                        item.name,
                        item.description.as_deref().unwrap_or("")
                    ))
                })
                .map(|(index, _)| index)
                .collect(),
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

    pub(in crate::cli::tui::app) fn selected_real_index(&self) -> usize {
        let indices = self.filtered_indices();
        indices
            .get(self.cursor_selected())
            .copied()
            .unwrap_or_else(|| {
                self.cursor_selected()
                    .min(self.menu_len().saturating_sub(1))
            })
    }

    fn menu_len(&self) -> usize {
        match self.menu {
            Menu::Main => fields::FIELDS.len(),
            Menu::Modules => self.modules.rows().len(),
            Menu::Share => self.module_keys.len(),
            Menu::Plugins => self.addons.plugins.len(),
            Menu::PluginDetail => self
                .detail_addon
                .map(|(_, index)| self.addons.plugin_fields(index).len())
                .unwrap_or(0),
            Menu::Effects => self.addons.effects.len(),
            Menu::EffectDetail => AddonField::EFFECT.len(),
            Menu::Extensions => self.addons.extensions.len(),
            Menu::ExtensionDetail => AddonField::EXTENSION.len(),
            Menu::Commands => self.addons.commands.len(),
            Menu::Layers => self.addons.layers.len(),
            Menu::LayerDetail => LayerField::ALL.len(),
            Menu::Resources => self.resources.len(),
            Menu::ModuleDetail => StyleField::ALL.len(),
            Menu::Logo => LogoField::ALL.len(),
            Menu::CustomX => CustomXField::ALL.len(),
            Menu::Advanced => AdvancedField::ALL.len(),
        }
    }
}
