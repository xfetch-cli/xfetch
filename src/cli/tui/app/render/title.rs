//! Preview title, options title and layer detail label.

use crate::cli::tui::app::App;
use crate::cli::tui::app::menu;
use crate::cli::tui::fields::{AddonTarget, Menu};

impl App {
    pub(super) fn main_title(&self) -> String {
        let mut title = if self.show_help {
            "help  ?/esc close".to_string()
        } else {
            format!(
                "preview  layout={}  theme={}  addons={}{}",
                self.layout,
                menu::theme_label(&self.theme),
                menu::on_off(self.preview_addons),
                if self.is_dirty() { "  [modified]" } else { "" }
            )
        };
        if self.palette {
            title.push_str("  palette");
        }
        title
    }

    pub(super) fn options_title(&self) -> String {
        if self.show_help {
            "help".to_string()
        } else if self.palette {
            if self.palette_query.is_empty() {
                "command palette  (type to filter, enter run, esc cancel)".to_string()
            } else {
                format!("command palette  /{}", self.palette_query)
            }
        } else if self.editor.is_some() {
            format!(
                "editing {}",
                self.editor.as_ref().map(|e| e.target.label()).unwrap_or("")
            )
        } else if self.menu == Menu::ModuleDetail {
            format!(
                "module style: {}",
                self.detail_module.as_deref().unwrap_or("")
            )
        } else if self.menu == Menu::Resources {
            format!(
                "resources: {}",
                self.resource_extension.as_deref().unwrap_or("extension")
            )
        } else if self.menu == Menu::LayerDetail {
            format!(
                "layer hooks: {}",
                self.detail_layer_name().unwrap_or_default()
            )
        } else if !self.filter.is_empty() || self.filter_edit {
            format!("{}  /{}", self.menu.title(), self.filter)
        } else {
            self.menu.title().to_string()
        }
    }

    pub(in crate::cli::tui) fn detail_layer_name(&self) -> Option<String> {
        match self.detail_addon {
            Some((AddonTarget::Layer, index)) => {
                self.addons.layers.get(index).map(|item| item.name.clone())
            }
            _ => None,
        }
    }
}
