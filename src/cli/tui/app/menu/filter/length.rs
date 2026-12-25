//! Row counts for every menu.

use super::super::super::App;
use crate::cli::tui::fields::{
    self, AddonField, AdvancedField, CustomXField, LayerField, LogoField, Menu,
};
use crate::cli::tui::style::StyleField;

impl App {
    pub(super) fn menu_len(&self) -> usize {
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
