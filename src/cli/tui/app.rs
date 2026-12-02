//! TUI state, key handling and the event loop.

use super::draw::{self, Screen};
use super::fields::{self, Field};
use super::modules::ModulePlan;
use super::platform::TerminalSession;
use super::preview::PreviewCache;
use super::save;
use crate::cli::args::Cli;
use crate::cli::share;
use crate::config::{Config, apply_theme_to_config, default_config_path, load_config_raw};
use crate::themes;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use std::io;
use std::path::PathBuf;

const HELP: &str = " q quit   s save   ↑/↓ move   ←/→ change   space toggle   h share   r refresh ";

pub(crate) struct App {
    config_path: PathBuf,
    base: Config,
    layout: String,
    theme: Option<String>,
    show_keys: bool,
    show_colors: bool,
    modules: ModulePlan,
    share_hide: Vec<String>,
    fields: Vec<Field>,
    selected: usize,
    scroll: usize,
    cache: PreviewCache,
    status: String,
}

impl App {
    pub(crate) fn new(cli: &Cli) -> Self {
        let config_path = cli
            .config
            .clone()
            .map(PathBuf::from)
            .unwrap_or_else(default_config_path);
        let base = load_config_raw(Some(config_path.display().to_string()));
        let layout = base.layout.clone().unwrap_or_else(|| "default".to_string());
        let theme = base.theme.clone();
        let show_keys = base.show_keys;
        let show_colors = base.show_colors;
        let share_hide = base.share_hide.clone();
        let modules = ModulePlan::new(&base);
        let fields = fields::build(&modules.field_keys(&share_hide));
        Self {
            config_path,
            base,
            layout,
            theme,
            show_keys,
            show_colors,
            modules,
            share_hide,
            fields,
            selected: 0,
            scroll: 0,
            cache: PreviewCache::new(),
            status: "ready".to_string(),
        }
    }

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

    fn preview_config(&self) -> Config {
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

    fn handle_key(&mut self, key: KeyEvent) -> io::Result<bool> {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return Ok(true);
        }
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => return Ok(true),
            KeyCode::Up | KeyCode::Char('k') => self.move_selection(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_selection(1),
            KeyCode::Left => self.adjust(-1),
            KeyCode::Right | KeyCode::Char(' ') | KeyCode::Enter => self.adjust(1),
            KeyCode::Char('h') => self.toggle_share(),
            KeyCode::Char('s') => self.save(),
            KeyCode::Char('r') => {
                self.cache.reset();
                self.status = "refreshing system data...".to_string();
            }
            _ => {}
        }
        Ok(false)
    }

    fn move_selection(&mut self, delta: isize) {
        if self.fields.is_empty() {
            return;
        }
        let len = self.fields.len() as isize;
        self.selected = (self.selected as isize + delta).rem_euclid(len) as usize;
    }

    fn adjust(&mut self, delta: isize) {
        let Some(field) = self.fields.get(self.selected).cloned() else {
            return;
        };
        match field {
            Field::Layout => {
                let index = crate::ui::LAYOUT_NAMES
                    .iter()
                    .position(|name| *name == self.layout);
                let len = crate::ui::LAYOUT_NAMES.len() as isize;
                let next = match index {
                    Some(index) => (index as isize + delta).rem_euclid(len) as usize,
                    None if delta < 0 => (len - 1) as usize,
                    None => 0,
                };
                self.layout = crate::ui::LAYOUT_NAMES[next].to_string();
                self.status = format!("layout: {}", self.layout);
            }
            Field::Theme => {
                let choices = self.theme_choices();
                if choices.is_empty() {
                    self.status = "no themes installed".to_string();
                    return;
                }
                let index = self
                    .theme
                    .as_ref()
                    .and_then(|theme| choices.iter().position(|choice| choice == theme));
                let len = choices.len() as isize;
                let next = match index {
                    Some(index) => (index as isize + delta).rem_euclid(len) as usize,
                    None if delta < 0 => (len - 1) as usize,
                    None => 0,
                };
                self.theme = Some(choices[next].clone());
                let mut effective = self.base.clone();
                apply_theme_to_config(&mut effective, self.theme.as_deref());
                if let Some(layout) = effective.layout {
                    self.layout = layout;
                }
                self.show_colors = effective.show_colors;
                self.status = format!("theme: {}", choices[next]);
            }
            Field::ShowKeys => {
                self.show_keys = !self.show_keys;
                self.status = format!("show_keys: {}", on_off(self.show_keys));
            }
            Field::ShowColors => {
                self.show_colors = !self.show_colors;
                self.status = format!("show_colors: {}", on_off(self.show_colors));
            }
            Field::Module(key) => {
                self.modules.toggle(&key);
                let state = if self.modules.is_enabled(&key) {
                    "shown"
                } else {
                    "hidden"
                };
                self.status = format!("{key}: {state}");
            }
        }
    }

    fn toggle_share(&mut self) {
        let Some(Field::Module(key)) = self.fields.get(self.selected) else {
            self.status = "select a module to edit share mode".to_string();
            return;
        };
        if self.share_hide.iter().any(|pattern| pattern == key) {
            self.share_hide.retain(|pattern| pattern != key);
            if share::is_hidden(key, &self.share_hide) {
                self.status = format!("{key}: still hidden by share_hide/defaults");
            } else {
                self.status = format!("{key}: visible in share mode");
            }
        } else if share::is_hidden(key, &self.share_hide) {
            self.status = format!("{key} is hidden by the built-in share policy or a wildcard");
        } else {
            self.share_hide.push(key.clone());
            self.status = format!("{key}: hidden in share mode");
        }
    }

    fn theme_choices(&self) -> Vec<String> {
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

    fn save(&mut self) {
        let modules = self.modules.save_modules();
        let modules_changed =
            serde_json::to_value(&modules).ok() != serde_json::to_value(&self.base.modules).ok();
        let share_changed = self.share_hide != self.base.share_hide;
        match save::save(
            &self.config_path,
            &self.layout,
            self.theme.as_deref(),
            self.show_keys,
            self.show_colors,
            modules_changed.then_some(&modules),
            share_changed.then_some(&self.share_hide),
        ) {
            Ok(()) => {
                self.status = if self.theme_overrides_visuals() {
                    "saved (active theme may override layout/show_colors)".to_string()
                } else {
                    "saved".to_string()
                }
            }
            Err(err) => self.status = format!("save failed: {err}"),
        }
    }

    fn theme_overrides_visuals(&self) -> bool {
        let Some(name) = &self.theme else {
            return false;
        };
        let Some(path) = crate::config::resolve_theme_path(name) else {
            return false;
        };
        let Ok(text) = std::fs::read_to_string(path) else {
            return false;
        };
        let Ok(value) = crate::config::parse_jsonc_str_strict(&text) else {
            return false;
        };
        value.get("layout").is_some() || value.get("show_colors").is_some()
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
            theme_label(&self.theme)
        );
        let screen = Screen {
            title: &title,
            help: HELP,
            preview: &preview,
            options: &options,
            status: &self.status,
        };
        draw::draw(&screen)
    }

    fn visible_options(&mut self, rows: usize) -> Vec<(bool, String)> {
        let rows = rows.max(1);
        if self.selected < self.scroll {
            self.scroll = self.selected;
        } else if self.selected >= self.scroll + rows {
            self.scroll = self.selected + 1 - rows;
        }
        self.scroll = self.scroll.min(self.selected.saturating_sub(rows - 1));
        self.fields
            .iter()
            .enumerate()
            .skip(self.scroll)
            .take(rows)
            .map(|(index, field)| (index == self.selected, self.field_text(field)))
            .collect()
    }

    fn field_text(&self, field: &Field) -> String {
        let label = fields::label(field);
        let value = match field {
            Field::Layout => self.layout.clone(),
            Field::Theme => theme_label(&self.theme),
            Field::ShowKeys => on_off(self.show_keys).to_string(),
            Field::ShowColors => on_off(self.show_colors).to_string(),
            Field::Module(key) => {
                let shown = if self.modules.is_enabled(key) {
                    "x"
                } else {
                    " "
                };
                let share = if share::is_hidden(key, &[]) {
                    "default"
                } else if self
                    .share_hide
                    .iter()
                    .any(|pattern| share::matches_hidden(key, pattern))
                {
                    "hidden"
                } else {
                    "show"
                };
                format!("[main:{shown}] [share:{share}]")
            }
        };
        format!("{label:<24} {value}")
    }
}

fn theme_label(theme: &Option<String>) -> String {
    theme.clone().unwrap_or_else(|| "(none)".to_string())
}

fn on_off(value: bool) -> &'static str {
    if value { "on" } else { "off" }
}
