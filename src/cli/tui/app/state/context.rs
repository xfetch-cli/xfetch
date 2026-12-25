//! Derived preview configuration and route snapshots.

use crate::cli::tui::app::{App, ContextSnapshot};
use crate::cli::tui::fields::Menu;
use crate::cli::tui::preview;
use crate::config::{Config, apply_theme_to_config};

impl App {
    pub(in crate::cli::tui::app) fn preview_config(&self) -> Config {
        let mut config = self.base.clone();
        apply_theme_to_config(&mut config, self.theme.as_deref());
        config.layout = Some(self.layout.clone());
        config.show_keys = self.show_keys;
        config.show_colors = self.show_colors;
        self.style.apply(&mut config);
        self.draft.apply(&mut config);
        config.modules = self
            .modules
            .preview_modules_with_plugins(self.preview_addons);
        config.info_plugins = self.addons.info_plugins.clone();
        preview::apply_execution_policy(&mut config, self.preview_addons);
        config
    }

    pub(in crate::cli::tui::app) fn snapshot(&self) -> ContextSnapshot {
        ContextSnapshot {
            config_path: self.config_path.clone(),
            base: self.base.clone(),
            layout: self.layout.clone(),
            theme: self.theme.clone(),
            show_keys: self.show_keys,
            show_colors: self.show_colors,
            preview_addons: self.preview_addons,
            layout_touched: self.layout_touched,
            theme_touched: self.theme_touched,
            show_keys_touched: self.show_keys_touched,
            show_colors_touched: self.show_colors_touched,
            modules: self.modules.clone(),
            module_keys: self.module_keys.clone(),
            share_hide: self.share_hide.clone(),
            addons: self.addons.clone(),
            style: self.style.clone(),
            draft: self.draft.clone(),
        }
    }

    pub(in crate::cli::tui::app) fn restore(&mut self, snapshot: ContextSnapshot) {
        self.config_path = snapshot.config_path;
        self.base = snapshot.base;
        self.layout = snapshot.layout;
        self.theme = snapshot.theme;
        self.show_keys = snapshot.show_keys;
        self.show_colors = snapshot.show_colors;
        self.preview_addons = snapshot.preview_addons;
        self.layout_touched = snapshot.layout_touched;
        self.theme_touched = snapshot.theme_touched;
        self.show_keys_touched = snapshot.show_keys_touched;
        self.show_colors_touched = snapshot.show_colors_touched;
        self.modules = snapshot.modules;
        self.module_keys = snapshot.module_keys;
        self.share_hide = snapshot.share_hide;
        self.addons = snapshot.addons;
        self.style = snapshot.style;
        self.draft = snapshot.draft;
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
        self.status = "returned to main config".to_string();
    }
}
