//! Starting editors for addon detail fields.

use crate::cli::tui::app::App;
use crate::cli::tui::fields::{AddonField, AddonTarget, Editor, EditorTarget};

impl App {
    pub(super) fn start_addon_editor(&mut self, target: AddonTarget) {
        let Some((current, index)) = self.detail_addon else {
            return;
        };
        if current != target {
            return;
        }
        let (fields, buffer): (&'static [AddonField], String) = match target {
            AddonTarget::Plugin => {
                let fields = self.addons.plugin_fields(index);
                let Some(field) = fields.get(self.detail_cursor.selected).copied() else {
                    return;
                };
                (fields, self.addons.plugin_option(index, field))
            }
            AddonTarget::Effect => {
                let Some(field) = AddonField::EFFECT.get(self.detail_cursor.selected).copied()
                else {
                    return;
                };
                (&AddonField::EFFECT, self.addons.effect_option(index, field))
            }
            AddonTarget::Extension => {
                let Some(field) = AddonField::EXTENSION
                    .get(self.detail_cursor.selected)
                    .copied()
                else {
                    return;
                };
                (
                    &AddonField::EXTENSION,
                    self.addons.extension_option(index, field),
                )
            }
            AddonTarget::Layer => return,
        };
        let Some(field) = fields.get(self.detail_cursor.selected).copied() else {
            return;
        };
        self.editor = Some(Editor::new(
            EditorTarget::Addon {
                target,
                index,
                field,
            },
            buffer,
        ));
    }
}
