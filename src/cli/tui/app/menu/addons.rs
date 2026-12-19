//! Text rows for addon, layer, command and detail menus.

use super::super::App;
use crate::cli::tui::fields::{AddonField, AdvancedField, CustomXField, LayerField, LogoField};
use crate::cli::tui::style::StyleField;

impl App {
    pub(super) fn plugin_text(&self, index: usize) -> String {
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

    pub(super) fn plugin_detail_text(&self, index: usize) -> String {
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

    pub(super) fn effect_text(&self, index: usize) -> String {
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

    pub(super) fn effect_detail_text(&self, index: usize) -> String {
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

    pub(super) fn extension_text(&self, index: usize) -> String {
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

    pub(super) fn extension_detail_text(&self, index: usize) -> String {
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

    pub(super) fn layer_text(&self, index: usize) -> String {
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

    pub(super) fn layer_detail_text(&self, field_index: usize) -> String {
        let Some((_, layer_index)) = self.detail_addon else {
            return String::new();
        };
        let Some(field) = LayerField::ALL.get(field_index).copied() else {
            return String::new();
        };
        let value = self.addons.layer_option(layer_index, field);
        let mark = if matches!(field, LayerField::PreFetch | LayerField::PostRender) {
            if value == "on" { "[x]" } else { "[ ]" }
        } else {
            "   "
        };
        format!(
            "{mark} {:<20} {}  (preview disabled)",
            field.label(),
            if value.is_empty() { "(empty)" } else { &value }
        )
    }

    fn layer_hooks(&self, name: &str) -> Vec<String> {
        self.addons
            .layer_hooks(name)
            .into_iter()
            .map(|hook| {
                match hook {
                    crate::config::LayerHook::PreFetch => "pre_fetch",
                    crate::config::LayerHook::PostRender => "post_render",
                }
                .to_string()
            })
            .collect()
    }

    pub(super) fn layers_hooked(&self) -> usize {
        self.addons
            .layer_configs
            .iter()
            .filter(|layer| !layer.hooks.is_empty())
            .count()
    }

    pub(super) fn command_text(&self, index: usize) -> String {
        let Some(item) = self.addons.commands.get(index) else {
            return String::new();
        };
        format!(
            "{:<20} {}",
            item.name,
            item.description.as_deref().unwrap_or("")
        )
    }

    pub(super) fn detail_text(&self, field: StyleField) -> String {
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

    pub(super) fn logo_text(&self, field: LogoField) -> String {
        let value = self.draft.logo_text(field);
        format!(
            "{:<20} {}",
            field.label(),
            if value.is_empty() { "(empty)" } else { &value }
        )
    }

    pub(super) fn custom_x_text(&self, field: CustomXField) -> String {
        let value = self.draft.custom_x_text(field);
        format!(
            "{:<16} {}",
            field.label(),
            if value.is_empty() { "(empty)" } else { &value }
        )
    }

    pub(super) fn advanced_text(&self, field: AdvancedField) -> String {
        let value = self.draft.advanced_text(field);
        format!("{:<20} {value}", field.label())
    }
}
