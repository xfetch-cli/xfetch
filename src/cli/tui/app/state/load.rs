//! Loading a nested config context into the app.

use crate::cli::tui::addons::AddonState;
use crate::cli::tui::app::App;
use crate::cli::tui::fields::{ConfigDraft, Menu};
use crate::cli::tui::modules::ModulePlan;
use crate::cli::tui::style::ModuleStyleState;
use crate::config::{apply_theme_to_config, load_config_raw};
use std::path::PathBuf;

impl App {
    pub(in crate::cli::tui::app) fn load_context(&mut self, path: PathBuf) {
        let base = load_config_raw(Some(path.display().to_string()));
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
        self.config_path = path;
        self.base = base;
        self.layout = layout;
        self.theme = theme;
        self.show_keys = show_keys;
        self.show_colors = show_colors;
        self.preview_addons = false;
        self.layout_touched = false;
        self.theme_touched = false;
        self.show_keys_touched = false;
        self.show_colors_touched = false;
        self.modules = modules;
        self.module_keys = module_keys;
        self.share_hide = share_hide;
        self.addons = addons;
        self.style = style;
        self.draft = draft;
        self.menu = Menu::Main;
        self.reset_cursors();
        self.detail_module = None;
        self.detail_addon = None;
        self.editor = None;
        self.filter.clear();
        self.filter_edit = false;
        self.show_help = false;
        self.palette = false;
        self.palette_query.clear();
        self.pending_confirm = None;
        self.cache.invalidate_info(false);
    }
}
