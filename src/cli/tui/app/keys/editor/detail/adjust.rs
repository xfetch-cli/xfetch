//! Adjusting addon and detail fields with left and right keys.

use crate::cli::tui::app::App;
use crate::cli::tui::fields::{
    AddonField, AddonTarget, AdvancedField, LayerField, LogoField, Menu,
};

impl App {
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
