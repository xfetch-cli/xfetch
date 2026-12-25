//! Layer list and detail rows.

use super::super::super::App;
use crate::cli::tui::fields::LayerField;

impl App {
    pub(in crate::cli::tui::app::menu) fn layer_text(&self, index: usize) -> String {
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

    pub(in crate::cli::tui::app::menu) fn layer_detail_text(&self, field_index: usize) -> String {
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

    pub(in crate::cli::tui::app::menu) fn layers_hooked(&self) -> usize {
        self.addons
            .layer_configs
            .iter()
            .filter(|layer| !layer.hooks.is_empty())
            .count()
    }
}
