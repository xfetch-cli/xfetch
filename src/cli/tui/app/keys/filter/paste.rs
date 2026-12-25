//! Paste routing into editor, filter or palette input.

use crate::cli::tui::app::App;

impl App {
    pub(in crate::cli::tui::app) fn handle_paste(&mut self, text: &str) {
        if let Some(editor) = &mut self.editor {
            editor.insert_str(text);
        } else if self.filter_edit {
            let cleaned: String = text.chars().filter(|ch| !ch.is_control()).collect();
            self.filter.push_str(&cleaned);
            let cursor = self.cursor();
            cursor.selected = 0;
            cursor.scroll = 0;
        } else if self.palette {
            let cleaned: String = text.chars().filter(|ch| !ch.is_control()).collect();
            self.palette_query.push_str(&cleaned);
            self.palette_cursor.selected = 0;
            self.palette_cursor.scroll = 0;
        }
    }
}
