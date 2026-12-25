//! App construction from CLI arguments.

use crate::cli::args::Cli;
use crate::cli::tui::addons::AddonState;
use crate::cli::tui::app::App;
use crate::cli::tui::fields::{ConfigDraft, Cursor, Menu};
use crate::cli::tui::modules::ModulePlan;
use crate::cli::tui::preview::PreviewCache;
use crate::cli::tui::style::ModuleStyleState;
use crate::config::{apply_theme_to_config, default_config_path, load_config_raw};
use std::path::PathBuf;

impl App {
    pub(crate) fn new(cli: &Cli) -> Self {
        let config_path = cli
            .config
            .clone()
            .map(PathBuf::from)
            .unwrap_or_else(default_config_path);
        let base = load_config_raw(Some(config_path.display().to_string()));
        let theme = base.theme.clone();
        let mut effective = base.clone();
        apply_theme_to_config(&mut effective, theme.as_deref());
        let layout = effective
            .layout
            .clone()
            .unwrap_or_else(|| "default".to_string());
        let show_keys = effective.show_keys;
        let show_colors = effective.show_colors;
        let mut share_hide = base.share_hide.clone();
        let mut seen = std::collections::HashSet::new();
        share_hide.retain(|pattern| seen.insert(pattern.clone()));
        let modules = ModulePlan::new(&base);
        let module_keys = modules.field_keys(&share_hide);
        let addons = AddonState::new(&base);
        let style = ModuleStyleState::new(&base);
        let draft = ConfigDraft::new(&effective);
        Self {
            config_path,
            base,
            layout,
            theme,
            show_keys,
            show_colors,
            preview_addons: false,
            layout_touched: false,
            theme_touched: false,
            show_keys_touched: false,
            show_colors_touched: false,
            modules,
            module_keys,
            share_hide,
            addons,
            style,
            draft,
            menu: Menu::Main,
            main_cursor: Cursor::default(),
            module_cursor: Cursor::default(),
            share_cursor: Cursor::default(),
            plugin_cursor: Cursor::default(),
            effect_cursor: Cursor::default(),
            extension_cursor: Cursor::default(),
            command_cursor: Cursor::default(),
            layer_cursor: Cursor::default(),
            resource_cursor: Cursor::default(),
            detail_cursor: Cursor::default(),
            logo_cursor: Cursor::default(),
            custom_cursor: Cursor::default(),
            advanced_cursor: Cursor::default(),
            palette_cursor: Cursor::default(),
            resources: Vec::new(),
            resource_extension: None,
            route_stack: Vec::new(),
            detail_module: None,
            detail_addon: None,
            editor: None,
            cache: PreviewCache::new(),
            status: "ready".to_string(),
            filter: String::new(),
            filter_edit: false,
            show_help: false,
            palette: false,
            palette_query: String::new(),
            pending_confirm: None,
        }
    }
}
