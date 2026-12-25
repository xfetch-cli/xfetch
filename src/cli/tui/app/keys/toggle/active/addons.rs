//! Toggling plugin, effect and extension activation rows.

use crate::cli::tui::app::App;
use crate::cli::tui::app::menu::on_off;

impl App {
    pub(super) fn toggle_plugin_at(&mut self, selected: usize) {
        let Some(item) = self.addons.plugins.get(selected).cloned() else {
            return;
        };
        let was_active = self.plugin_is_active(&item.name);
        let module = format!("plugin:{}", item.name);
        if was_active {
            if self.addons.plugin_active(&item.name) {
                self.addons.toggle_plugin(&item);
            }
            self.modules.set_plugin(&module, false);
        } else {
            if !self.addons.plugin_active(&item.name) {
                self.addons.toggle_plugin(&item);
            }
            if item.kind != "logo_animation" {
                self.modules.set_plugin(&module, true);
            }
        }
        self.cache.invalidate_info(false);
        self.status = format!(
            "plugin {}: {} (preview_addons {})",
            item.name,
            if was_active { "disabled" } else { "enabled" },
            on_off(self.preview_addons)
        );
    }

    pub(super) fn toggle_effect_at(&mut self, selected: usize) {
        let Some(item) = self.addons.effects.get(selected).cloned() else {
            return;
        };
        let was_active = self.addons.effect_active(&item.name);
        self.addons.toggle_effect(&item.name);
        self.status = format!(
            "effect {}: {} (effects never run in preview)",
            item.name,
            if was_active { "disabled" } else { "enabled" }
        );
    }

    pub(super) fn toggle_extension_at(&mut self, selected: usize) {
        let Some(item) = self.addons.extensions.get(selected).cloned() else {
            return;
        };
        let was_active = self.addons.extension_active(&item.name);
        self.addons.toggle_extension(&item.name);
        self.status = format!(
            "extension {}: {} (providers not run in preview)",
            item.name,
            if was_active { "disabled" } else { "enabled" }
        );
    }
}
