//! Plugin activation synchronization for module toggles.

use crate::cli::tui::addons::AddonItem;
use crate::cli::tui::app::App;

impl App {
    pub(super) fn sync_plugin_activation(&mut self, name: &str, enabled: bool) {
        let item = self
            .addons
            .plugins
            .iter()
            .find(|item| item.name == name)
            .cloned()
            .unwrap_or_else(|| AddonItem {
                name: name.to_string(),
                kind: "info_provider".to_string(),
                description: None,
            });
        if self.addons.plugin_active(name) != enabled {
            self.addons.toggle_plugin(&item);
        }
        self.cache.invalidate_info(false);
    }
}
