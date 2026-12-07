//! Cursor handling and the text of the options menu.

use super::App;
use crate::cli::share;
use crate::cli::tui::fields::{
    self, AddonField, AdvancedField, Cursor, CustomXField, Field, LogoField, Menu,
};
use crate::cli::tui::style::StyleField;

impl App {
    pub(super) fn cursor(&mut self) -> &mut Cursor {
        match self.menu {
            Menu::Main => &mut self.main_cursor,
            Menu::Modules => &mut self.module_cursor,
            Menu::Share => &mut self.share_cursor,
            Menu::Plugins => &mut self.plugin_cursor,
            Menu::PluginDetail => &mut self.detail_cursor,
            Menu::Effects => &mut self.effect_cursor,
            Menu::EffectDetail => &mut self.detail_cursor,
            Menu::Extensions => &mut self.extension_cursor,
            Menu::ExtensionDetail => &mut self.detail_cursor,
            Menu::Commands => &mut self.command_cursor,
            Menu::Layers => &mut self.layer_cursor,
            Menu::Resources => &mut self.resource_cursor,
            Menu::ModuleDetail => &mut self.detail_cursor,
            Menu::Logo => &mut self.logo_cursor,
            Menu::CustomX => &mut self.custom_cursor,
            Menu::Advanced => &mut self.advanced_cursor,
        }
    }

    pub(super) fn active_len(&self) -> usize {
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
            Menu::Resources => self.resources.len(),
            Menu::ModuleDetail => StyleField::ALL.len(),
            Menu::Logo => LogoField::ALL.len(),
            Menu::CustomX => CustomXField::ALL.len(),
            Menu::Advanced => AdvancedField::ALL.len(),
        }
    }

    pub(super) fn visible_options(&mut self, rows: usize) -> Vec<(bool, String)> {
        let rows = rows.max(1);
        let len = self.active_len();
        let menu = self.menu;
        let (selected, scroll) = {
            let cursor = self.cursor();
            if len == 0 {
                cursor.selected = 0;
                cursor.scroll = 0;
                return Vec::new();
            }
            cursor.selected = cursor.selected.min(len - 1);
            if cursor.selected < cursor.scroll {
                cursor.scroll = cursor.selected;
            } else if cursor.selected >= cursor.scroll + rows {
                cursor.scroll = cursor.selected + 1 - rows;
            }
            cursor.scroll = cursor.scroll.min(cursor.selected.saturating_sub(rows - 1));
            (cursor.selected, cursor.scroll)
        };

        (scroll..len.min(scroll + rows))
            .map(|index| {
                let text = match menu {
                    Menu::Main => self.main_text(fields::FIELDS[index]),
                    Menu::Modules => self.module_row_text(index),
                    Menu::Share => self.share_text(&self.module_keys[index]),
                    Menu::Plugins => self.plugin_text(index),
                    Menu::PluginDetail => self.plugin_detail_text(index),
                    Menu::Effects => self.effect_text(index),
                    Menu::EffectDetail => self.effect_detail_text(index),
                    Menu::Extensions => self.extension_text(index),
                    Menu::ExtensionDetail => self.extension_detail_text(index),
                    Menu::Commands => self.command_text(index),
                    Menu::Layers => self.layer_text(index),
                    Menu::Resources => self.resource_text(index),
                    Menu::ModuleDetail => self.detail_text(StyleField::ALL[index]),
                    Menu::Logo => self.logo_text(LogoField::ALL[index]),
                    Menu::CustomX => self.custom_x_text(CustomXField::ALL[index]),
                    Menu::Advanced => self.advanced_text(AdvancedField::ALL[index]),
                };
                (index == selected, text)
            })
            .collect()
    }

    fn main_text(&self, field: Field) -> String {
        let value = match field {
            Field::Layout => self.layout.clone(),
            Field::Theme => theme_label(&self.theme),
            Field::ShowKeys => on_off(self.show_keys).to_string(),
            Field::ShowColors => on_off(self.show_colors).to_string(),
            Field::PreviewAddons => {
                if self.preview_addons {
                    "on (info plugins; providers/effects/animations off)".to_string()
                } else {
                    "off (core-only preview)".to_string()
                }
            }
            Field::Modules => {
                let rows = self.modules.rows();
                let shown = rows
                    .iter()
                    .filter(|row| {
                        row.key
                            .as_deref()
                            .is_some_and(|key| self.modules.is_enabled(key))
                    })
                    .count();
                format!("{shown} shown  →")
            }
            Field::Share => format!("{} rule(s) excl. defaults  →", self.share_hide.len()),
            Field::Plugins => {
                let active = self
                    .addons
                    .plugins
                    .iter()
                    .filter(|item| self.plugin_is_active(&item.name))
                    .count();
                format!("{active}/{} active  →", self.addons.plugins.len())
            }
            Field::Effects => {
                let active = self
                    .addons
                    .effects
                    .iter()
                    .filter(|item| self.addons.effect_active(&item.name))
                    .count();
                format!("{active}/{} active  →", self.addons.effects.len())
            }
            Field::Extensions => {
                let active = self
                    .addons
                    .extensions
                    .iter()
                    .filter(|item| self.addons.extension_active(&item.name))
                    .count();
                format!("{active}/{} active  →", self.addons.extensions.len())
            }
            Field::Commands => format!("{} installed  →", self.addons.commands.len()),
            Field::Layers => format!(
                "{} installed, {} hooked  →",
                self.addons.layers.len(),
                self.layers_hooked()
            ),
            Field::Logo => {
                let path = self
                    .draft
                    .logo_text(LogoField::Path)
                    .or_else_nonempty(self.draft.logo_text(LogoField::Ascii));
                if path.is_empty() {
                    "→".to_string()
                } else {
                    format!("{path}  →")
                }
            }
            Field::CustomX => "→".to_string(),
            Field::Advanced => {
                let daemon = if self.draft.advanced_text(AdvancedField::Daemon) == "on" {
                    "daemon on"
                } else {
                    "daemon off"
                };
                format!("{daemon}  →")
            }
        };
        format!("{:<24} {value}", fields::label(field))
    }

    fn module_row_text(&self, index: usize) -> String {
        let rows = self.modules.rows();
        let Some(row) = rows.get(index) else {
            return String::new();
        };
        let indent = "  ".repeat(row.depth);
        if let Some(key) = &row.key {
            let shown = if self.modules.is_enabled(key) {
                "x"
            } else {
                " "
            };
            format!(
                "{indent}{key:<24} [main:{shown}] [share:{}]",
                self.share_state(key)
            )
        } else {
            format!(
                "{indent}{:<24} [group]",
                row.title.as_deref().unwrap_or_default()
            )
        }
    }

    fn share_text(&self, key: &str) -> String {
        let shown = if self.modules.is_enabled(key) {
            "x"
        } else {
            " "
        };
        format!("{key:<24} [share:{}] [main:{shown}]", self.share_state(key))
    }

    fn resource_text(&self, index: usize) -> String {
        let Some(resource) = self.resources.get(index) else {
            return String::new();
        };
        let name = if resource.name.is_empty() {
            &resource.id
        } else {
            &resource.name
        };
        let lock = if resource.writable { "" } else { " [ro]" };
        format!("{name:<20} {}{lock}", resource.path)
    }

    fn plugin_text(&self, index: usize) -> String {
        let Some(item) = self.addons.plugins.get(index) else {
            return String::new();
        };
        let mark = if self.plugin_is_active(&item.name) {
            "x"
        } else {
            " "
        };
        format!(
            "[{mark}] {:<20} ({}) {}",
            item.name,
            item.kind,
            item.description.as_deref().unwrap_or("")
        )
    }

    fn plugin_detail_text(&self, index: usize) -> String {
        let Some((_, plugin_index)) = self.detail_addon else {
            return String::new();
        };
        let fields = self.addons.plugin_fields(plugin_index);
        let Some(field) = fields.get(index).copied() else {
            return String::new();
        };
        let value = self.addons.plugin_option(plugin_index, field);
        format!(
            "{:<14} {}",
            field.label(),
            if value.is_empty() { "(empty)" } else { &value }
        )
    }

    fn effect_text(&self, index: usize) -> String {
        let Some(item) = self.addons.effects.get(index) else {
            return String::new();
        };
        let mark = if self.addons.effect_active(&item.name) {
            "x"
        } else {
            " "
        };
        format!(
            "[{mark}] {:<20} {}",
            item.name,
            item.description.as_deref().unwrap_or("")
        )
    }

    fn effect_detail_text(&self, index: usize) -> String {
        let Some((_, effect_index)) = self.detail_addon else {
            return String::new();
        };
        let Some(field) = AddonField::EFFECT.get(index).copied() else {
            return String::new();
        };
        let value = self.addons.effect_option(effect_index, field);
        format!(
            "{:<14} {}",
            field.label(),
            if value.is_empty() { "(empty)" } else { &value }
        )
    }

    fn extension_text(&self, index: usize) -> String {
        let Some(item) = self.addons.extensions.get(index) else {
            return String::new();
        };
        let mark = if self.addons.extension_active(&item.name) {
            "x"
        } else {
            " "
        };
        format!(
            "[{mark}] {:<20} {}",
            item.name,
            item.description.as_deref().unwrap_or("")
        )
    }

    fn extension_detail_text(&self, index: usize) -> String {
        let Some((_, extension_index)) = self.detail_addon else {
            return String::new();
        };
        let Some(field) = AddonField::EXTENSION.get(index).copied() else {
            return String::new();
        };
        let value = self.addons.extension_option(extension_index, field);
        format!(
            "{:<14} {}",
            field.label(),
            if value.is_empty() { "(empty)" } else { &value }
        )
    }

    fn layer_text(&self, index: usize) -> String {
        let Some(item) = self.addons.layers.get(index) else {
            return String::new();
        };
        let hooks = self.layer_hooks(&item.name);
        if hooks.is_empty() {
            format!(
                "{:<20} {}",
                item.name,
                item.description.as_deref().unwrap_or("")
            )
        } else {
            format!(
                "{:<20} {}  [{}]",
                item.name,
                item.description.as_deref().unwrap_or(""),
                hooks.join(", ")
            )
        }
    }

    fn layer_hooks(&self, name: &str) -> Vec<String> {
        self.base
            .layers
            .iter()
            .find(|layer| layer.layer == name)
            .map(|layer| {
                layer
                    .hooks
                    .iter()
                    .map(|hook| {
                        match hook {
                            crate::config::LayerHook::PreFetch => "pre_fetch",
                            crate::config::LayerHook::PostRender => "post_render",
                        }
                        .to_string()
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    fn layers_hooked(&self) -> usize {
        self.base
            .layers
            .iter()
            .filter(|layer| !layer.hooks.is_empty())
            .count()
    }

    fn command_text(&self, index: usize) -> String {
        let Some(item) = self.addons.commands.get(index) else {
            return String::new();
        };
        format!(
            "{:<20} {}",
            item.name,
            item.description.as_deref().unwrap_or("")
        )
    }

    fn detail_text(&self, field: StyleField) -> String {
        let Some(module) = &self.detail_module else {
            return String::new();
        };
        let value = self.style.get(module, field);
        format!(
            "{:<10} {}",
            field.label(),
            if value.is_empty() { "(empty)" } else { &value }
        )
    }

    fn logo_text(&self, field: LogoField) -> String {
        let value = self.draft.logo_text(field);
        format!(
            "{:<20} {}",
            field.label(),
            if value.is_empty() { "(empty)" } else { &value }
        )
    }

    fn custom_x_text(&self, field: CustomXField) -> String {
        let value = self.draft.custom_x_text(field);
        format!(
            "{:<16} {}",
            field.label(),
            if value.is_empty() { "(empty)" } else { &value }
        )
    }

    fn advanced_text(&self, field: AdvancedField) -> String {
        let value = self.draft.advanced_text(field);
        format!("{:<20} {value}", field.label())
    }

    pub(super) fn plugin_is_active(&self, name: &str) -> bool {
        self.addons.plugin_active(name) || self.modules.is_plugin_enabled(&format!("plugin:{name}"))
    }

    fn share_state(&self, key: &str) -> &'static str {
        if share::is_hidden(key, &[]) {
            "default"
        } else if self
            .share_hide
            .iter()
            .any(|pattern| share::matches_hidden(key, pattern))
        {
            "hidden"
        } else {
            "show"
        }
    }
}

trait NonEmptyOption {
    fn or_else_nonempty(self, fallback: String) -> String;
}

impl NonEmptyOption for String {
    fn or_else_nonempty(self, fallback: String) -> String {
        if self.is_empty() { fallback } else { self }
    }
}

pub(super) fn theme_label(theme: &Option<String>) -> String {
    theme.clone().unwrap_or_else(|| "(none)".to_string())
}

pub(super) fn on_off(value: bool) -> &'static str {
    if value { "on" } else { "off" }
}
