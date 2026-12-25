//! Opening extension resources and resource config contexts.

use crate::cli::tui::app::App;
use crate::cli::tui::fields::Menu;

impl App {
    pub(in crate::cli::tui::app::keys) fn open_resources(&mut self) {
        if self.active_len() == 0 {
            self.status = "no matches".to_string();
            return;
        }
        let selected = self.selected_real_index();
        let Some(item) = self.addons.extensions.get(selected).cloned() else {
            return;
        };
        let provider = self
            .addons
            .providers
            .iter()
            .find(|provider| provider.extension == item.name)
            .cloned()
            .unwrap_or_else(|| crate::config::ConfigProviderConfig {
                extension: item.name.clone(),
                ..crate::config::ConfigProviderConfig::default()
            });
        let current = serde_json::to_value(&self.base).unwrap_or(serde_json::Value::Null);
        match crate::extensions::describe_config_provider(&provider, &current) {
            Ok(resources) if resources.is_empty() => {
                self.status = format!("{} exposes no editable resources", item.name);
            }
            Ok(resources) => {
                self.resources = resources;
                self.resource_extension = Some(item.name.clone());
                self.menu = Menu::Resources;
                self.resource_cursor.selected = 0;
                self.status = format!("{} resources: enter edits", item.name);
            }
            Err(err) => self.status = format!("describe failed: {err}"),
        }
    }

    pub(in crate::cli::tui::app::keys) fn open_resource(&mut self) {
        if self.active_len() == 0 {
            self.status = "no matches".to_string();
            return;
        }
        let selected = self.selected_real_index();
        let Some(resource) = self.resources.get(selected).cloned() else {
            return;
        };
        if !resource.writable {
            self.status = format!("{} is read-only", resource.name);
            return;
        }
        let path = crate::ui::expand_path(&resource.path);
        if !path.is_file() {
            self.status = format!("resource not found: {}", path.display());
            return;
        }
        self.route_stack.push(self.snapshot());
        self.load_context(path.clone());
        self.status = format!("editing {} · esc returns", path.display());
    }
}
