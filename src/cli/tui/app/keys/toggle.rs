//! Toggling options, plugin sync and opening addon views.

use super::super::App;
use super::super::menu::on_off;
use crate::cli::tui::addons::AddonItem;
use crate::cli::tui::fields::{AddonTarget, Menu};

impl App {
    pub(super) fn toggle_active(&mut self) {
        if self.active_len() == 0 {
            self.status = "no matches".to_string();
            return;
        }
        let selected = self.selected_real_index();
        match self.menu {
            Menu::Modules => {
                let Some(row) = self.modules.rows().get(selected).cloned() else {
                    return;
                };
                let Some(key) = row.key else {
                    self.status = "use e to rename or o to dissolve this group".to_string();
                    return;
                };
                let was_enabled = self.modules.is_enabled(&key);
                self.modules.toggle(&key);
                let now_enabled = self.modules.is_enabled(&key);
                if let Some(name) = key.strip_prefix("plugin:") {
                    self.sync_plugin_activation(name, now_enabled);
                } else {
                    let _ = was_enabled;
                }
                let state = if now_enabled { "shown" } else { "hidden" };
                self.status = format!("{key}: {state}");
            }
            Menu::Share => {
                let Some(key) = self.module_keys.get(selected).cloned() else {
                    return;
                };
                self.toggle_share_key(&key);
            }
            Menu::Plugins => {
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
            Menu::Effects => {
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
            Menu::Extensions => {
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
            Menu::Main
            | Menu::ModuleDetail
            | Menu::PluginDetail
            | Menu::EffectDetail
            | Menu::ExtensionDetail
            | Menu::LayerDetail
            | Menu::Commands
            | Menu::Layers
            | Menu::Resources
            | Menu::Logo
            | Menu::CustomX
            | Menu::Advanced => {}
        }
    }

    fn sync_plugin_activation(&mut self, name: &str, enabled: bool) {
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

    pub(super) fn open_addon_detail(&mut self, target: AddonTarget) {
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

    pub(super) fn open_resources(&mut self) {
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

    pub(super) fn open_resource(&mut self) {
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

    pub(super) fn open_module(&mut self) {
        let Some(row) = self.selected_row() else {
            return;
        };
        if row.is_group() {
            self.start_group_editor(&row, false);
            return;
        }
        let Some(key) = row.key else {
            return;
        };
        self.detail_module = Some(key.clone());
        self.menu = Menu::ModuleDetail;
        self.detail_cursor.selected = 0;
        self.status = format!("style {key}: enter edits a field");
    }
}
