//! Opening addon detail views.

use crate::cli::tui::app::App;
use crate::cli::tui::fields::{AddonTarget, Menu};

impl App {
    pub(in crate::cli::tui::app::keys) fn open_addon_detail(&mut self, target: AddonTarget) {
        if self.active_len() == 0 {
            self.status = "no matches".to_string();
            return;
        }
        let index = match target {
            AddonTarget::Layer => self.selected_real_index(),
            _ => self.selected_real_index(),
        };
        let exists = match target {
            AddonTarget::Plugin => index < self.addons.plugins.len(),
            AddonTarget::Effect => index < self.addons.effects.len(),
            AddonTarget::Extension => index < self.addons.extensions.len(),
            AddonTarget::Layer => index < self.addons.layers.len(),
        };
        if !exists {
            return;
        }
        self.detail_addon = Some((target, index));
        self.menu = match target {
            AddonTarget::Plugin => Menu::PluginDetail,
            AddonTarget::Effect => Menu::EffectDetail,
            AddonTarget::Extension => Menu::ExtensionDetail,
            AddonTarget::Layer => Menu::LayerDetail,
        };
        self.detail_cursor.selected = 0;
        self.status = "enter edits; toggle fields with space".to_string();
    }
}
