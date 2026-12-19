//! Activating and adjusting addon and detail fields.

use super::super::super::App;
use crate::cli::tui::fields::{
    self, AddonField, AddonTarget, AdvancedField, LayerField, LogoField, Menu,
};

impl App {
    pub(in crate::cli::tui::app::keys) fn activate_detail(&mut self) {
        match self.menu {
            Menu::Advanced => {
                let Some(field) = AdvancedField::ALL
                    .get(self.advanced_cursor.selected)
                    .copied()
                else {
                    return;
                };
                if fields::ConfigDraft::advanced_is_toggle(field) {
                    self.draft.cycle_advanced(field, 1);
                    self.status = format!("{}: {}", field.label(), self.draft.advanced_text(field));
                } else {
                    self.start_editor();
                }
            }
            Menu::PluginDetail => {
                let Some((AddonTarget::Plugin, index)) = self.detail_addon else {
                    return;
                };
                let fields = self.addons.plugin_fields(index);
                let Some(field) = fields.get(self.detail_cursor.selected).copied() else {
                    return;
                };
                if field == AddonField::Loop {
                    let _ = self.addons.toggle_plugin_option(index, field);
                    self.status = format!(
                        "{}: {}",
                        field.label(),
                        self.addons.plugin_option(index, field)
                    );
                } else {
                    self.start_editor();
                }
            }
            Menu::LayerDetail => {
                let Some((_, index)) = self.detail_addon else {
                    return;
                };
                let Some(field) = LayerField::ALL.get(self.detail_cursor.selected).copied() else {
                    return;
                };
                if matches!(field, LayerField::PreFetch | LayerField::PostRender) {
                    let _ = self.addons.toggle_layer_field(index, field);
                    self.status = format!(
                        "{}: {}",
                        field.label(),
                        self.addons.layer_option(index, field)
                    );
                } else {
                    self.start_editor();
                }
            }
            Menu::EffectDetail | Menu::ExtensionDetail => self.start_editor(),
            Menu::Logo | Menu::CustomX => self.start_editor(),
            _ => {}
        }
    }

    pub(in crate::cli::tui::app::keys) fn adjust_detail(&mut self, delta: isize) {
        match self.menu {
            Menu::Logo => {
                let Some(field) = LogoField::ALL.get(self.logo_cursor.selected).copied() else {
                    return;
                };
                self.draft.cycle_logo(field, delta);
                self.status = format!("{}: {}", field.label(), self.draft.logo_text(field));
            }
            Menu::Advanced => {
                let Some(field) = AdvancedField::ALL
                    .get(self.advanced_cursor.selected)
                    .copied()
                else {
                    return;
                };
                self.draft.cycle_advanced(field, delta);
                self.status = format!("{}: {}", field.label(), self.draft.advanced_text(field));
            }
            Menu::PluginDetail => {
                let Some((AddonTarget::Plugin, index)) = self.detail_addon else {
                    return;
                };
                let fields = self.addons.plugin_fields(index);
                let Some(field) = fields.get(self.detail_cursor.selected).copied() else {
                    return;
                };
                if field == AddonField::Loop {
                    let _ = self.addons.toggle_plugin_option(index, field);
                    self.status = format!(
                        "{}: {}",
                        field.label(),
                        self.addons.plugin_option(index, field)
                    );
                }
            }
            Menu::LayerDetail => {
                let Some((AddonTarget::Layer, index)) = self.detail_addon else {
                    return;
                };
                let Some(field) = LayerField::ALL.get(self.detail_cursor.selected).copied() else {
                    return;
                };
                if matches!(field, LayerField::PreFetch | LayerField::PostRender) {
                    let _ = self.addons.toggle_layer_field(index, field);
                    self.status = format!(
                        "{}: {}",
                        field.label(),
                        self.addons.layer_option(index, field)
                    );
                }
            }
            _ => {}
        }
    }
}
