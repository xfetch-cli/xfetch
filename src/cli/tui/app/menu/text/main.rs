//! Main menu text rows.

use super::super::super::App;
use super::super::{on_off, theme_label};
use super::nonempty::NonEmptyOption;
use crate::cli::tui::fields::{self, AdvancedField, Field, LogoField};

impl App {
    pub(in crate::cli::tui::app::menu) fn main_text(&self, field: Field) -> String {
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
}
