//! Command, module style and draft field rows.

use super::super::super::App;
use crate::cli::tui::fields::{AdvancedField, CustomXField, LogoField};
use crate::cli::tui::style::StyleField;

impl App {
    pub(in crate::cli::tui::app::menu) fn command_text(&self, index: usize) -> String {
        let Some(item) = self.addons.commands.get(index) else {
            return String::new();
        };
        format!(
            "{:<20} {}",
            item.name,
            item.description.as_deref().unwrap_or("")
        )
    }

    pub(in crate::cli::tui::app::menu) fn detail_text(&self, field: StyleField) -> String {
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

    pub(in crate::cli::tui::app::menu) fn logo_text(&self, field: LogoField) -> String {
        let value = self.draft.logo_text(field);
        format!(
            "{:<20} {}",
            field.label(),
            if value.is_empty() { "(empty)" } else { &value }
        )
    }

    pub(in crate::cli::tui::app::menu) fn custom_x_text(&self, field: CustomXField) -> String {
        let value = self.draft.custom_x_text(field);
        format!(
            "{:<16} {}",
            field.label(),
            if value.is_empty() { "(empty)" } else { &value }
        )
    }

    pub(in crate::cli::tui::app::menu) fn advanced_text(&self, field: AdvancedField) -> String {
        let value = self.draft.advanced_text(field);
        format!("{:<20} {value}", field.label())
    }
}
