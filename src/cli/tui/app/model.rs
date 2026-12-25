//! App state, route snapshots and confirmation actions.

use crate::cli::tui::addons::AddonState;
use crate::cli::tui::fields::{AddonTarget, ConfigDraft, Cursor, Editor, Menu};
use crate::cli::tui::modules::ModulePlan;
use crate::cli::tui::preview::PreviewCache;
use crate::cli::tui::style::ModuleStyleState;
use crate::config::Config;
use std::path::PathBuf;
use xfetch_extension_api::ProviderResource;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::cli::tui) enum ConfirmAction {
    Quit,
    DiscardRoute,
}

pub(super) struct ContextSnapshot {
    pub(super) config_path: PathBuf,
    pub(super) base: Config,
    pub(super) layout: String,
    pub(super) theme: Option<String>,
    pub(super) show_keys: bool,
    pub(super) show_colors: bool,
    pub(super) preview_addons: bool,
    pub(super) layout_touched: bool,
    pub(super) theme_touched: bool,
    pub(super) show_keys_touched: bool,
    pub(super) show_colors_touched: bool,
    pub(super) modules: ModulePlan,
    pub(super) module_keys: Vec<String>,
    pub(super) share_hide: Vec<String>,
    pub(super) addons: AddonState,
    pub(super) style: ModuleStyleState,
    pub(super) draft: ConfigDraft,
}

pub(crate) struct App {
    pub(super) config_path: PathBuf,
    pub(super) base: Config,
    pub(super) layout: String,
    pub(super) theme: Option<String>,
    pub(super) show_keys: bool,
    pub(super) show_colors: bool,
    pub(super) preview_addons: bool,
    pub(super) layout_touched: bool,
    pub(super) theme_touched: bool,
    pub(super) show_keys_touched: bool,
    pub(super) show_colors_touched: bool,
    pub(super) modules: ModulePlan,
    pub(super) module_keys: Vec<String>,
    pub(super) share_hide: Vec<String>,
    pub(super) addons: AddonState,
    pub(super) style: ModuleStyleState,
    pub(super) draft: ConfigDraft,
    pub(super) menu: Menu,
    pub(super) main_cursor: Cursor,
    pub(super) module_cursor: Cursor,
    pub(super) share_cursor: Cursor,
    pub(super) plugin_cursor: Cursor,
    pub(super) effect_cursor: Cursor,
    pub(super) extension_cursor: Cursor,
    pub(super) command_cursor: Cursor,
    pub(super) layer_cursor: Cursor,
    pub(super) resource_cursor: Cursor,
    pub(super) detail_cursor: Cursor,
    pub(super) logo_cursor: Cursor,
    pub(super) custom_cursor: Cursor,
    pub(super) advanced_cursor: Cursor,
    pub(super) palette_cursor: Cursor,
    pub(super) resources: Vec<ProviderResource>,
    pub(super) resource_extension: Option<String>,
    pub(super) route_stack: Vec<ContextSnapshot>,
    pub(super) detail_module: Option<String>,
    pub(super) detail_addon: Option<(AddonTarget, usize)>,
    pub(super) editor: Option<Editor>,
    pub(super) cache: PreviewCache,
    pub(super) status: String,
    pub(super) filter: String,
    pub(super) filter_edit: bool,
    pub(super) show_help: bool,
    pub(super) palette: bool,
    pub(super) palette_query: String,
    pub(super) pending_confirm: Option<ConfirmAction>,
}
