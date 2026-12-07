//! TUI state, key handling and the event loop.

mod keys;
mod menu;
mod save;
mod state;

use super::addons::AddonState;
use super::draw::{self, Screen};
use super::fields::{AddonTarget, ConfigDraft, Cursor, Editor, Menu};
use super::modules::ModulePlan;
use super::platform::TerminalSession;
use super::preview::PreviewCache;
use super::style::ModuleStyleState;
use crate::config::Config;
use crossterm::event::{self, Event, KeyEventKind};
use std::io;
use std::path::PathBuf;
use xfetch_extension_api::ProviderResource;

const HELP_MAIN: &str =
    " q quit   s save   ↑/↓ move   ←/→ change   enter open   space toggle   r refresh ";
const HELP_MENU: &str = " q quit   s save   ↑/↓ move   space toggle   h share   esc/← back ";
const HELP_MODULES: &str =
    " space toggle   enter style   J/K reorder   g group   i in   o out   e rename/dissolve ";
const HELP_DETAIL: &str = " q quit   s save   ↑/↓ field   enter edit   esc/← back ";
const HELP_EDITOR: &str = " type value   enter save   esc cancel ";

struct ContextSnapshot {
    config_path: PathBuf,
    base: Config,
    layout: String,
    theme: Option<String>,
    show_keys: bool,
    show_colors: bool,
    preview_addons: bool,
    layout_touched: bool,
    theme_touched: bool,
    show_keys_touched: bool,
    show_colors_touched: bool,
    modules: ModulePlan,
    module_keys: Vec<String>,
    share_hide: Vec<String>,
    addons: AddonState,
    style: ModuleStyleState,
    draft: ConfigDraft,
}

pub(crate) struct App {
    config_path: PathBuf,
    base: Config,
    layout: String,
    theme: Option<String>,
    show_keys: bool,
    show_colors: bool,
    preview_addons: bool,
    layout_touched: bool,
    theme_touched: bool,
    show_keys_touched: bool,
    show_colors_touched: bool,
    modules: ModulePlan,
    module_keys: Vec<String>,
    share_hide: Vec<String>,
    addons: AddonState,
    style: ModuleStyleState,
    draft: ConfigDraft,
    menu: Menu,
    main_cursor: Cursor,
    module_cursor: Cursor,
    share_cursor: Cursor,
    plugin_cursor: Cursor,
    effect_cursor: Cursor,
    extension_cursor: Cursor,
    command_cursor: Cursor,
    layer_cursor: Cursor,
    resource_cursor: Cursor,
    detail_cursor: Cursor,
    logo_cursor: Cursor,
    custom_cursor: Cursor,
    advanced_cursor: Cursor,
    resources: Vec<ProviderResource>,
    resource_extension: Option<String>,
    route_stack: Vec<ContextSnapshot>,
    detail_module: Option<String>,
    detail_addon: Option<(AddonTarget, usize)>,
    editor: Option<Editor>,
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
        let options = if let Some(editor) = &self.editor {
            vec![(
                true,
                format!("{:<10} {}_", editor.target.label(), editor.buffer),
            )]
        } else {
            self.visible_options(options_height.saturating_sub(2))
        };
        let title = format!(
            "preview  layout={}  theme={}  addons={}",
            self.layout,
            menu::theme_label(&self.theme),
            menu::on_off(self.preview_addons)
        );
        let options_title = if let Some(editor) = &self.editor {
            format!("editing {}", editor.target.label())
        } else if self.menu == Menu::ModuleDetail {
            format!(
                "module style: {}",
                self.detail_module.as_deref().unwrap_or("")
            )
        } else if self.menu == Menu::Resources {
            format!(
                "resources: {}",
                self.resource_extension.as_deref().unwrap_or("extension")
            )
        } else {
            self.menu.title().to_string()
        };
        let help = if self.editor.is_some() {
            HELP_EDITOR
        } else if self.menu == Menu::ModuleDetail {
            HELP_DETAIL
        } else if self.menu == Menu::Modules {
            HELP_MODULES
        } else if self.menu == Menu::Main {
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
