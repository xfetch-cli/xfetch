//! Main TUI draw routine.

use crate::cli::tui::app::App;
use crate::cli::tui::draw::{self, Screen};
use std::io;

impl App {
    pub(in crate::cli::tui::app) fn draw(&mut self) -> io::Result<()> {
        let (width, height) = crossterm::terminal::size()?;
        let width = width as usize;
        let height = height as usize;
        let preview_height = draw::preview_height(height);
        let options_height = draw::options_height(height);
        let config = self.preview_config();
        let preview = if self.show_help {
            self.help_lines(width.saturating_sub(4))
        } else {
            self.cache.render(
                &config,
                width.saturating_sub(4),
                preview_height.saturating_sub(2),
            )
        };
        let options = if let Some(editor) = &self.editor {
            vec![(
                true,
                editor.display(editor.target.label(), width.saturating_sub(4)),
            )]
        } else if self.palette {
            self.visible_palette_options(options_height.saturating_sub(2))
        } else {
            self.visible_options(options_height.saturating_sub(2))
        };
        let title = self.main_title();
        let options_title = self.options_title();
        let help = self.help_text();
        let screen = Screen {
            title: &title,
            help,
            preview: &preview,
            options_title: &options_title,
            options: &options,
            status: &self.status,
        };
        draw::draw(&screen)
    }
}
