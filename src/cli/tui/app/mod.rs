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

const HELP_MAIN: &str = " ↑/↓ move  ←/→ change  enter open  space toggle  / filter  : palette  ? help  s save  r refresh ";
const HELP_MENU: &str =
    " ↑/↓ move  space toggle  enter open  / filter  ? help  s save  esc/← back ";
const HELP_MODULES: &str =
    " space toggle  enter style  J/K reorder  g group  i in  o out  e rename/dissolve  h share ";
const HELP_DETAIL: &str =
    " ↑/↓ field  ←/→ change  enter edit  space toggle  ? help  s save  esc back ";
const HELP_EDITOR: &str =
    " type  ←/→ home/end  ctrl-a/e/u/w  ctrl-z/y undo/redo  enter save  esc cancel ";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ConfirmAction {
    Quit,
    DiscardRoute,
}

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
    palette_cursor: Cursor,
    resources: Vec<ProviderResource>,
    resource_extension: Option<String>,
    route_stack: Vec<ContextSnapshot>,
    detail_module: Option<String>,
    detail_addon: Option<(AddonTarget, usize)>,
    editor: Option<Editor>,
    cache: PreviewCache,
    status: String,
    filter: String,
    filter_edit: bool,
    show_help: bool,
    palette: bool,
    palette_query: String,
    pending_confirm: Option<ConfirmAction>,
}

impl App {
    pub(crate) fn run(&mut self) -> io::Result<()> {
        let default_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            crate::cli::tui::platform::restore_terminal();
            default_hook(info);
        }));
        let mut session = TerminalSession::enter()?;
        let result = self.event_loop();
        session.restore();
        let _ = std::panic::take_hook();
        result
    }

    fn event_loop(&mut self) -> io::Result<()> {
        loop {
            self.draw()?;
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    if self.handle_key(key)? {
                        break;
                    }
                }
                Event::Paste(text) => self.handle_paste(&text),
                _ => {}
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
        let mut title = if self.show_help {
            "help  ?/esc close".to_string()
        } else {
            format!(
                "preview  layout={}  theme={}  addons={}{}",
                self.layout,
                menu::theme_label(&self.theme),
                menu::on_off(self.preview_addons),
                if self.is_dirty() { "  [modified]" } else { "" }
            )
        };
        if self.palette {
            title.push_str("  palette");
        }
        let options_title = if self.show_help {
            "help".to_string()
        } else if self.palette {
            if self.palette_query.is_empty() {
                "command palette  (type to filter, enter run, esc cancel)".to_string()
            } else {
                format!("command palette  /{}", self.palette_query)
            }
        } else if self.editor.is_some() {
            format!(
                "editing {}",
                self.editor.as_ref().map(|e| e.target.label()).unwrap_or("")
            )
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
        } else if self.menu == Menu::LayerDetail {
            format!(
                "layer hooks: {}",
                self.detail_layer_name().unwrap_or_default()
            )
        } else if !self.filter.is_empty() || self.filter_edit {
            format!("{}  /{}", self.menu.title(), self.filter)
        } else {
            self.menu.title().to_string()
        };
        let help = if self.show_help {
            " ? or esc closes help "
        } else if self.palette {
            " type to filter   ↑/↓ move   enter run   esc cancel "
        } else if self.editor.is_some() {
            HELP_EDITOR
        } else if self.filter_edit {
            " type to filter   enter apply   backspace delete   esc clear "
        } else if self.menu == Menu::ModuleDetail || self.menu == Menu::LayerDetail {
            HELP_DETAIL
        } else if self.menu == Menu::Modules {
            HELP_MODULES
        } else if self.menu == Menu::Main {
            HELP_MAIN
        } else if self.menu == Menu::PluginDetail
            || self.menu == Menu::EffectDetail
            || self.menu == Menu::ExtensionDetail
            || self.menu == Menu::Logo
            || self.menu == Menu::Advanced
            || self.menu == Menu::CustomX
        {
            HELP_DETAIL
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

    fn help_lines(&self, width: usize) -> Vec<String> {
        let lines = [
            "== Global ==",
            "  q / Ctrl-C  quit (asks before discarding changes)   s save   r refresh",
            "  / filter   : or Ctrl-P palette   ? help   esc back (← on lists) or clear filter",
            "  ↑/↓ j/k move   PgUp/PgDn page   Home/End first/last",
            "== Menus ==",
            "  enter open/edit   space/→ toggle   ←/→ change   h share in Modules/Share",
            "  J/K reorder   g/e/i/o group/rename/indent/outdent   d describe command/layer",
            "== Text editor ==",
            "  ←/→ Home/End move   Backspace/Del delete   Ctrl-A/E start/end",
            "  Ctrl-U / Ctrl-W kill line / word   Ctrl-Z / Ctrl-Y undo/redo",
            "  paste inserts text without submitting   enter apply   esc cancel",
            "== Addons ==",
            "  plugin:<name> modules show [plugin]; toggles stay synced with activation",
            "  Layers: enter edits pre_fetch/post_render hooks, args and timeout",
            "  preview_addons runs info plugins; effects, providers and animations stay off",
        ];
        lines
            .iter()
            .map(|line| draw::fit_plain(line, width))
            .collect()
    }

    pub(super) fn detail_layer_name(&self) -> Option<String> {
        match self.detail_addon {
            Some((AddonTarget::Layer, index)) => {
                self.addons.layers.get(index).map(|item| item.name.clone())
            }
            _ => None,
        }
    }
}
