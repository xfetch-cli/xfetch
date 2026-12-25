//! Starting editors for module style and detail fields.

use crate::cli::tui::app::App;
use crate::cli::tui::fields::{
    AddonTarget, AdvancedField, CustomXField, Editor, EditorTarget, LayerField, LogoField, Menu,
};
use crate::cli::tui::style::StyleField;

impl App {
    pub(in crate::cli::tui::app::keys) fn start_editor(&mut self) {
        match self.menu {
            Menu::ModuleDetail => {
                let Some(module) = self.detail_module.clone() else {
                    return;
                };
                let Some(field) = StyleField::ALL.get(self.detail_cursor.selected).copied() else {
                    return;
                };
                let buffer = self.style.get(&module, field);
                self.editor = Some(Editor::new(EditorTarget::Style { module, field }, buffer));
            }
            Menu::PluginDetail => self.start_addon_editor(AddonTarget::Plugin),
            Menu::EffectDetail => self.start_addon_editor(AddonTarget::Effect),
            Menu::ExtensionDetail => self.start_addon_editor(AddonTarget::Extension),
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
                    return;
                }
                let buffer = self.addons.layer_option(index, field);
                self.editor = Some(Editor::new(EditorTarget::Layer { index, field }, buffer));
            }
            Menu::Logo => {
                let Some(field) = LogoField::ALL.get(self.logo_cursor.selected).copied() else {
                    return;
                };
                self.editor = Some(Editor::new(
                    EditorTarget::Logo(field),
                    self.draft.logo_text(field),
                ));
            }
            Menu::CustomX => {
                let Some(field) = CustomXField::ALL.get(self.custom_cursor.selected).copied()
                else {
                    return;
                };
                self.editor = Some(Editor::new(
                    EditorTarget::CustomX(field),
                    self.draft.custom_x_text(field),
                ));
            }
            Menu::Advanced => {
                let Some(field) = AdvancedField::ALL
                    .get(self.advanced_cursor.selected)
                    .copied()
                else {
                    return;
                };
                self.editor = Some(Editor::new(
                    EditorTarget::Advanced(field),
                    self.draft.advanced_text(field),
                ));
            }
            _ => return,
        }
        self.status = "type value: enter saves, esc cancels".to_string();
    }
}
