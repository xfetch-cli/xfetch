//! Text rows for main, module, share and resource menus.

use super::super::App;
use super::{on_off, theme_label};
use crate::cli::share;
use crate::cli::tui::fields::{self, AdvancedField, Field, LogoField};

impl App {
    pub(super) fn main_text(&self, field: Field) -> String {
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

    pub(super) fn module_row_text(&self, index: usize) -> String {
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
            let badge = if key.starts_with("plugin:") {
                " [plugin]"
            } else {
                ""
            };
            format!(
                "{indent}{key:<24}{badge} [main:{shown}] [share:{}]",
                self.share_state(key)
            )
        } else {
            format!(
                "{indent}{:<24} [group]",
                row.title.as_deref().unwrap_or_default()
            )
        }
    }

    pub(super) fn share_text(&self, key: &str) -> String {
        let shown = if self.modules.is_enabled(key) {
            "x"
        } else {
            " "
        };
        format!("{key:<24} [share:{}] [main:{shown}]", self.share_state(key))
    }

    pub(super) fn resource_text(&self, index: usize) -> String {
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
