//! App construction, derived configuration and theme discovery.

use super::App;
use crate::cli::args::Cli;
use crate::cli::tui::fields::{Cursor, Menu};
use crate::cli::tui::modules::ModulePlan;
use crate::cli::tui::preview::PreviewCache;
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
            menu: Menu::Main,
            main_cursor: Cursor::default(),
            module_cursor: Cursor::default(),
            share_cursor: Cursor::default(),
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
        config.modules = self.modules.preview_modules();
        config.info_plugins.clear();
        config.config_providers.clear();
        config.effects = None;
        config.logo_animation = None;
        config.daemon = false;
        config.daemon_live = false;
        config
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
