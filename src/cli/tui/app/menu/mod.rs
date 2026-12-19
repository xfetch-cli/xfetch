//! Cursor handling and the text of the options menu.

mod addons;
mod filter;
mod palette;
mod text;

pub(super) use palette::PaletteAction;

use super::App;
use crate::cli::tui::fields::{self, AdvancedField, Cursor, CustomXField, LogoField, Menu};
use crate::cli::tui::style::StyleField;
use palette::PALETTE_ACTIONS;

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
            Menu::LayerDetail => &mut self.detail_cursor,
            Menu::Resources => &mut self.resource_cursor,
            Menu::ModuleDetail => &mut self.detail_cursor,
            Menu::Logo => &mut self.logo_cursor,
            Menu::CustomX => &mut self.custom_cursor,
            Menu::Advanced => &mut self.advanced_cursor,
        }
    }

    pub(super) fn active_len(&self) -> usize {
        self.filtered_indices().len()
    }

    pub(super) fn visible_options(&mut self, rows: usize) -> Vec<(bool, String)> {
        let rows = rows.max(1);
        let indices = self.filtered_indices();
        let len = indices.len();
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
            cursor.scroll = cursor.scroll.min(len.saturating_sub(rows));
            (cursor.selected, cursor.scroll)
        };

        (scroll..len.min(scroll + rows))
            .map(|position| {
                let index = indices[position];
                let text = match menu {
                    Menu::Main => self.main_text(fields::FIELDS[index]),
                    Menu::Modules => self.module_row_text(index),
                    Menu::Share => self.share_text(&self.module_keys[index]),
                    Menu::Plugins => self.plugin_text(index),
                    Menu::PluginDetail => self.plugin_detail_text(position),
                    Menu::Effects => self.effect_text(index),
                    Menu::EffectDetail => self.effect_detail_text(position),
                    Menu::Extensions => self.extension_text(index),
                    Menu::ExtensionDetail => self.extension_detail_text(position),
                    Menu::Commands => self.command_text(index),
                    Menu::Layers => self.layer_text(index),
                    Menu::LayerDetail => self.layer_detail_text(position),
                    Menu::Resources => self.resource_text(index),
                    Menu::ModuleDetail => self.detail_text(StyleField::ALL[index]),
                    Menu::Logo => self.logo_text(LogoField::ALL[index]),
                    Menu::CustomX => self.custom_x_text(CustomXField::ALL[index]),
                    Menu::Advanced => self.advanced_text(AdvancedField::ALL[index]),
                };
                (position == selected, text)
            })
            .collect()
    }

    pub(super) fn palette_actions(&self) -> Vec<(PaletteAction, String)> {
        let query = self.palette_query.trim().to_ascii_lowercase();
        let mut matches: Vec<(&PaletteAction, &str, &str, u8)> = PALETTE_ACTIONS
            .iter()
            .filter_map(|(action, label, keywords)| {
                if query.is_empty() {
                    return Some((action, *label, *keywords, 0));
                }
                if label.to_ascii_lowercase().contains(&query) {
                    return Some((action, *label, *keywords, 0));
                }
                if keywords.contains(&query) {
                    return Some((action, *label, *keywords, 1));
                }
                None
            })
            .collect();
        matches.sort_by_key(|(_, _, _, rank)| *rank);
        matches
            .into_iter()
            .map(|(action, label, _, _)| (*action, label.to_string()))
            .collect()
    }

    pub(super) fn visible_palette_options(&mut self, rows: usize) -> Vec<(bool, String)> {
        let rows = rows.max(1);
        let actions = self.palette_actions();
        let len = actions.len();
        let (selected, scroll) = {
            let cursor = &mut self.palette_cursor;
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
            cursor.scroll = cursor.scroll.min(len.saturating_sub(rows));
            (cursor.selected, cursor.scroll)
        };
        (scroll..len.min(scroll + rows))
            .map(|position| {
                let (_, label) = &actions[position];
                (position == selected, format!("  {label}"))
            })
            .collect()
    }

    pub(super) fn plugin_is_active(&self, name: &str) -> bool {
        self.addons.plugin_active(name) || self.modules.is_plugin_enabled(&format!("plugin:{name}"))
    }
}

pub(super) fn theme_label(theme: &Option<String>) -> String {
    theme.clone().unwrap_or_else(|| "(none)".to_string())
}

pub(super) fn on_off(value: bool) -> &'static str {
    if value { "on" } else { "off" }
}
