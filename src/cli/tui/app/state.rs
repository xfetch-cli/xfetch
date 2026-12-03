//! App construction, derived configuration and theme discovery.

use super::App;
use crate::cli::args::Cli;
use crate::cli::tui::addons::AddonState;
use crate::cli::tui::fields::{Cursor, Menu};
use crate::cli::tui::modules::ModulePlan;
use crate::cli::tui::preview::PreviewCache;
use crate::cli::tui::style::ModuleStyleState;
use crate::config::{Config, apply_theme_to_config, default_config_path, load_config_raw};
use crate::themes;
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
        Self {
            config_path,
            base,
            layout,
            theme,
            show_keys,
            show_colors,
            modules,
            module_keys,
            share_hide,
            addons,
            style,
            menu: Menu::Main,
            main_cursor: Cursor::default(),
            module_cursor: Cursor::default(),
            share_cursor: Cursor::default(),
            plugin_cursor: Cursor::default(),
            effect_cursor: Cursor::default(),
            extension_cursor: Cursor::default(),
            resource_cursor: Cursor::default(),
            detail_cursor: Cursor::default(),
            resources: Vec::new(),
            resource_extension: None,
            route_stack: Vec::new(),
            detail_module: None,
            editor: None,
            cache: PreviewCache::new(),
            status: "ready".to_string(),
        }
    }

    pub(super) fn preview_config(&self) -> Config {
        let mut config = self.base.clone();
        apply_theme_to_config(&mut config, self.theme.as_deref());
        config.layout = Some(self.layout.clone());
        config.show_keys = self.show_keys;
        config.show_colors = self.show_colors;
        self.style.apply(&mut config);
        config.modules = self.modules.preview_modules();
        config.info_plugins.clear();
        config.config_providers.clear();
        config.effects = None;
        config.logo_animation = None;
        config.daemon = false;
        config.daemon_live = false;
        config
    }

    pub(super) fn snapshot(&self) -> super::ContextSnapshot {
        super::ContextSnapshot {
            config_path: self.config_path.clone(),
            base: self.base.clone(),
            layout: self.layout.clone(),
            theme: self.theme.clone(),
            show_keys: self.show_keys,
            show_colors: self.show_colors,
            modules: self.modules.clone(),
            module_keys: self.module_keys.clone(),
            share_hide: self.share_hide.clone(),
            addons: self.addons.clone(),
            style: self.style.clone(),
        }
    }

    pub(super) fn restore(&mut self, snapshot: super::ContextSnapshot) {
        self.config_path = snapshot.config_path;
        self.base = snapshot.base;
        self.layout = snapshot.layout;
        self.theme = snapshot.theme;
        self.show_keys = snapshot.show_keys;
        self.show_colors = snapshot.show_colors;
        self.modules = snapshot.modules;
        self.module_keys = snapshot.module_keys;
        self.share_hide = snapshot.share_hide;
        self.addons = snapshot.addons;
        self.style = snapshot.style;
        self.menu = Menu::Main;
        self.main_cursor = Cursor::default();
        self.module_cursor = Cursor::default();
        self.share_cursor = Cursor::default();
        self.plugin_cursor = Cursor::default();
        self.effect_cursor = Cursor::default();
        self.extension_cursor = Cursor::default();
        self.resource_cursor = Cursor::default();
        self.detail_cursor = Cursor::default();
        self.detail_module = None;
        self.editor = None;
        self.cache.reset();
        self.status = "returned to main config".to_string();
    }

    pub(super) fn load_context(&mut self, path: PathBuf) {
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
        self.config_path = path;
        self.base = base;
        self.layout = layout;
        self.theme = theme;
        self.show_keys = show_keys;
        self.show_colors = show_colors;
        self.modules = modules;
        self.module_keys = module_keys;
        self.share_hide = share_hide;
        self.addons = addons;
        self.style = style;
        self.menu = Menu::Main;
        self.main_cursor = Cursor::default();
        self.module_cursor = Cursor::default();
        self.share_cursor = Cursor::default();
        self.plugin_cursor = Cursor::default();
        self.effect_cursor = Cursor::default();
        self.extension_cursor = Cursor::default();
        self.resource_cursor = Cursor::default();
        self.detail_cursor = Cursor::default();
        self.detail_module = None;
        self.editor = None;
        self.cache.reset();
    }

    pub(super) fn theme_choices(&self) -> Vec<String> {
        let mut choices: Vec<String> = themes::list_themes()
            .unwrap_or_default()
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        if let Some(current) = &self.theme
            && !choices.contains(current)
        {
            choices.push(current.clone());
        }
        choices
    }
}
