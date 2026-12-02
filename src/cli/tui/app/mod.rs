//! TUI state, key handling and the event loop.

mod keys;
mod menu;
mod save;
mod state;

use super::draw::{self, Screen};
use super::fields::{Cursor, Menu};
use super::modules::ModulePlan;
use super::platform::TerminalSession;
use super::preview::PreviewCache;
use crate::config::Config;
use crossterm::event::{self, Event, KeyEventKind};
use std::io;
use std::path::PathBuf;

const HELP_MAIN: &str =
    " q quit   s save   ↑/↓ move   ←/→ change   enter open   space toggle   r refresh ";
const HELP_MENU: &str = " q quit   s save   ↑/↓ move   space toggle   h share   esc/← back ";

pub(crate) struct App {
    config_path: PathBuf,
    base: Config,
    layout: String,
    theme: Option<String>,
    show_keys: bool,
    show_colors: bool,
    modules: ModulePlan,
    module_keys: Vec<String>,
    share_hide: Vec<String>,
    menu: Menu,
    main_cursor: Cursor,
    module_cursor: Cursor,
    share_cursor: Cursor,
    cache: PreviewCache,
    status: String,
}

impl App {
    pub(crate) fn run(&mut self) -> io::Result<()> {
        let mut session = TerminalSession::enter()?;
        let result = self.event_loop();
        session.restore();
        result
    }

    fn event_loop(&mut self) -> io::Result<()> {
        loop {
            self.draw()?;
            if let Event::Key(key) = event::read()?
                && key.kind == KeyEventKind::Press
                && self.handle_key(key)?
            {
                break;
            }
        }
        Ok(())
    }

    fn draw(&mut self) -> io::Result<()> {
        let (width, height) = crossterm::terminal::size()?;
        let width = width as usize;
        let height = height as usize;
        let preview_height = draw::preview_height(height);
        let options_height = draw::options_height(height);
        let config = self.preview_config();
        let preview = self.cache.render(
            &config,
            width.saturating_sub(4),
            preview_height.saturating_sub(2),
        );
        let options = self.visible_options(options_height.saturating_sub(2));
        let title = format!(
            "preview  layout={}  theme={}",
            self.layout,
            menu::theme_label(&self.theme)
        );
        let options_title = self.menu.title().to_string();
        let help = if self.menu == Menu::Main {
            HELP_MAIN
        } else {
            HELP_MENU
        };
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
