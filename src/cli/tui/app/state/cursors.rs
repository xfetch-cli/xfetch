//! Cursor reset helpers for route restore and context loading.

use crate::cli::tui::app::App;
use crate::cli::tui::fields::Cursor;

impl App {
    pub(super) fn reset_cursors(&mut self) {
        self.main_cursor = Cursor::default();
        self.module_cursor = Cursor::default();
        self.share_cursor = Cursor::default();
        self.plugin_cursor = Cursor::default();
        self.effect_cursor = Cursor::default();
        self.extension_cursor = Cursor::default();
        self.command_cursor = Cursor::default();
        self.layer_cursor = Cursor::default();
        self.resource_cursor = Cursor::default();
        self.detail_cursor = Cursor::default();
        self.logo_cursor = Cursor::default();
        self.custom_cursor = Cursor::default();
        self.advanced_cursor = Cursor::default();
        self.palette_cursor = Cursor::default();
    }
}
