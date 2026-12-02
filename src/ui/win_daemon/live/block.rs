use super::reload::ReloadWatch;
use crate::config::{Config, ModuleConfig, load_config};
use crate::info::Info;
use crate::plugins::AnimationFrame;
use crate::ui::layout;
use crate::ui::logo;
use crate::ui::nodes::prepare_render_tree;
use crate::ui::print::LOGO_INFO_GAP;
use crossterm::terminal::size;

pub(super) struct LiveBlock {
    pub(super) frames: Vec<AnimationFrame>,
    pub(super) ascii_width: usize,
    pub(super) force_plain_logo: bool,
    pub(super) config: Config,
    pub(super) content_lines: Vec<String>,
    reload: bool,
    watch: ReloadWatch,
}

impl LiveBlock {
    pub(super) fn build(config: &Config, config_path: Option<&str>, reload: bool) -> Self {
        let modules = live_modules(config);
        let live_cfg = live_config(config, &modules);
        let (ascii_lines, image_printed, ascii_width, _) = logo::get_logo_data(&live_cfg);
        let (frames, force_plain_logo) =
            logo::build_logo_frames(&live_cfg, &ascii_lines, image_printed);
        let content_lines = build_content_lines(
            &Info::with_config(&live_cfg, false).0,
            &live_cfg,
            ascii_width,
        );
        let mut watch = ReloadWatch::default();
        if reload {
            watch.snapshot(&live_cfg, config_path);
        }
        Self {
            frames,
            ascii_width,
            force_plain_logo,
            config: live_cfg,
            content_lines,
            reload,
            watch,
        }
    }

    pub(super) fn refresh_content(&mut self) {
        let fresh = Info::with_config(&self.config, false).0;
        self.content_lines = build_content_lines(&fresh, &self.config, self.ascii_width);
    }

    pub(super) fn maybe_reload(&mut self, config_path: Option<&str>) -> bool {
        if !self.reload {
            return false;
        }
        let Some(cp) = config_path else {
            return false;
        };
        if !self.watch.changed(&self.config, Some(cp)) {
            return false;
        }

        let fresh = load_config(Some(cp.to_string()));
        self.watch.snapshot(&fresh, Some(cp));
        let modules = live_modules(&fresh);
        let live_cfg = live_config(&fresh, &modules);
        let (ascii_lines, image_printed, ascii_width, _) = logo::get_logo_data(&live_cfg);
        let (frames, force_plain_logo) =
            logo::build_logo_frames(&live_cfg, &ascii_lines, image_printed);
        self.config = live_cfg;
        self.frames = frames;
        self.ascii_width = ascii_width;
        self.force_plain_logo = force_plain_logo;
        self.refresh_content();
        true
    }
}

pub(in crate::ui::win_daemon) fn live_modules(config: &Config) -> Vec<String> {
    match &config.daemon_live_modules {
        Some(list) => list.clone(),
        None => crate::info::platform::windows::live::LIVE_MODULES
            .iter()
            .map(|module| module.to_string())
            .collect(),
    }
}

pub(in crate::ui::win_daemon) fn live_config(config: &Config, modules: &[String]) -> Config {
    let mut live = config.clone();
    live.modules = modules
        .iter()
        .map(|key| ModuleConfig::Simple(key.clone()))
        .collect();
    live
}

fn build_content_lines(info: &Info, config: &Config, ascii_width: usize) -> Vec<String> {
    let nodes = prepare_render_tree(info, &config.modules, config);
    let term_width = size().map(|(w, _)| w as usize).unwrap_or(80);
    let gap_base = config.logo_gap.unwrap_or(12) as usize;
    let gap = console::measure_text_width(LOGO_INFO_GAP) + gap_base;
    let mut available_width = term_width.saturating_sub(ascii_width + gap);
    if available_width < 10 && term_width > 40 {
        available_width = term_width.saturating_sub(ascii_width.max(12));
    }
    let mut lines = layout::get_content_lines(&nodes, config, Some(available_width));
    if config.no_color {
        lines = lines
            .iter()
            .map(|line| console::strip_ansi_codes(line).to_string())
            .collect();
    }
    lines
}
