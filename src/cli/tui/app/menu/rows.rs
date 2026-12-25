//! Visible menu rows with cursor scrolling and text dispatch.

use super::super::App;
use crate::cli::tui::fields::{self, AdvancedField, CustomXField, LogoField, Menu};
use crate::cli::tui::style::StyleField;

impl App {
    pub(in crate::cli::tui::app) fn visible_options(&mut self, rows: usize) -> Vec<(bool, String)> {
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
}
