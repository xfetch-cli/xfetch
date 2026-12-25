//! Palette action matching and visible palette rows.

use super::super::App;
use super::palette::{PALETTE_ACTIONS, PaletteAction};

impl App {
    pub(in crate::cli::tui::app) fn palette_actions(&self) -> Vec<(PaletteAction, String)> {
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

    pub(in crate::cli::tui::app) fn visible_palette_options(
        &mut self,
        rows: usize,
    ) -> Vec<(bool, String)> {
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
}
