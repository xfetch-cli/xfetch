use super::WORKER_LIVE;
use super::console::{
    console_hung_up, create_stop_event, daemon_files, enable_vt, remove_files, restore_terminal,
    setup_worker_console, spawn_worker, stop_live_daemon, stop_requested, worker_mode,
    write_pid_file, write_rows_file,
};
use super::render::{build_frame_buffer, daemon_state, move_to_prompt};
use crate::config::{Config, ModuleConfig, default_themes_dir, load_config};
use crate::info::Info;
use crate::plugins::AnimationFrame;
use crate::ui::layout;
use crate::ui::logo;
use crate::ui::nodes::prepare_render_tree;
use crate::ui::print::LOGO_INFO_GAP;
use console::strip_ansi_codes;
use crossterm::terminal::size;
use std::io::{IsTerminal, Write, stdout};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

const POLL_MS: u64 = 100;

struct LiveBlock {
    frames: Vec<AnimationFrame>,
    ascii_width: usize,
    force_plain_logo: bool,
    config: Config,
    content_lines: Vec<String>,
    reload: bool,
    watch: ReloadWatch,
}

impl LiveBlock {
    fn build(config: &Config, config_path: Option<&str>, reload: bool) -> Self {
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

    fn refresh_content(&mut self) {
        let fresh = Info::with_config(&self.config, false).0;
        self.content_lines = build_content_lines(&fresh, &self.config, self.ascii_width);
    }

    fn maybe_reload(&mut self, config_path: Option<&str>) -> bool {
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

pub(super) fn live_modules(config: &Config) -> Vec<String> {
    match &config.daemon_live_modules {
        Some(list) => list.clone(),
        None => crate::info::platform::windows::live::LIVE_MODULES
            .iter()
            .map(|module| module.to_string())
            .collect(),
    }
}

pub(super) fn live_config(config: &Config, modules: &[String]) -> Config {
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
            .map(|line| strip_ansi_codes(line).to_string())
            .collect();
    }
    lines
}

fn theme_file_path(name: &str) -> PathBuf {
    default_themes_dir().join(format!("{name}.jsonc"))
}

fn file_mtime(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path)
        .ok()
        .and_then(|meta| meta.modified().ok())
}

#[derive(Default)]
pub(super) struct ReloadWatch {
    config: Option<SystemTime>,
    theme: Option<SystemTime>,
}

impl ReloadWatch {
    pub(super) fn snapshot(&mut self, config: &Config, config_path: Option<&str>) {
        self.config = config_path.and_then(|path| file_mtime(Path::new(path)));
        self.theme = config
            .theme
            .as_ref()
            .and_then(|theme| file_mtime(&theme_file_path(theme)));
    }

    pub(super) fn changed(&self, config: &Config, config_path: Option<&str>) -> bool {
        let cfg_now = config_path.and_then(|path| file_mtime(Path::new(path)));
        let theme_now = config
            .theme
            .as_ref()
            .and_then(|theme| file_mtime(&theme_file_path(theme)));
        self.config != cfg_now || self.theme != theme_now
    }
}

fn run_live_worker(mut block: LiveBlock, config_path: Option<String>) {
    let files = daemon_files(true);
    setup_worker_console(&files);
    let event = create_stop_event();

    let mut out = stdout();
    let mut state = daemon_state(
        &block.frames,
        block.ascii_width,
        &block.content_lines,
        &block.config,
    );
    let mut last_size = size().ok();
    let mut frame_index = 0usize;
    let mut last_refresh = Instant::now();
    let mut first = true;

    loop {
        if stop_requested(event) || console_hung_up() {
            break;
        }

        let cur_size = match size() {
            Ok(size) => size,
            Err(_) => break,
        };
        let resized = Some(cur_size) != last_size;
        if resized {
            last_size = Some(cur_size);
            state = daemon_state(
                &block.frames,
                block.ascii_width,
                &block.content_lines,
                &block.config,
            );
        }

        let now = Instant::now();
        let default_refresh = crate::info::platform::windows::live::DEFAULT_LIVE_REFRESH_SECS;
        let interval = Duration::from_secs(
            block
                .config
                .daemon_live_refresh
                .unwrap_or(default_refresh)
                .max(1),
        );
        let refreshed = now.duration_since(last_refresh) >= interval;
        if refreshed {
            block.refresh_content();
            state = daemon_state(
                &block.frames,
                block.ascii_width,
                &block.content_lines,
                &block.config,
            );
            last_refresh = now;
        }

        let reloaded = block.maybe_reload(config_path.as_deref());
        if reloaded {
            state = daemon_state(
                &block.frames,
                block.ascii_width,
                &block.content_lines,
                &block.config,
            );
            frame_index = 0;
            last_refresh = now;
        }

        let animated = block.frames.len() > 1;
        if first || animated || resized || refreshed || reloaded {
            let frame = &block.frames[frame_index];
            let buffer = build_frame_buffer(
                frame,
                &state,
                &block.content_lines,
                &block.config,
                block.force_plain_logo,
            );
            if out.write_all(buffer.as_bytes()).is_err() || out.flush().is_err() {
                break;
            }
            frame_index = (frame_index + 1) % block.frames.len();
            first = false;
        }

        let sleep_ms = if animated {
            block.frames[frame_index].delay_ms.max(1)
        } else {
            POLL_MS
        };
        std::thread::sleep(Duration::from_millis(sleep_ms));
    }

    remove_files(&files);
    restore_terminal();
    std::process::exit(0);
}

/// Entry point for the live stats daemon (`daemon_live: true` in config).
pub fn draw_live_daemon(_info: &Info, config: &Config, config_path: Option<String>, reload: bool) {
    if worker_mode() == Some(WORKER_LIVE) {
        let block = LiveBlock::build(config, config_path.as_deref(), reload);
        run_live_worker(block, config_path);
        return;
    }
    if !stdout().is_terminal() {
        return;
    }
    if let Ok((w, h)) = size()
        && (w == 0 || h == 0)
    {
        return;
    }
    if !enable_vt() {
        eprintln!("xfetch: live daemon mode requires a terminal with ANSI support.");
        return;
    }

    let block = LiveBlock::build(config, config_path.as_deref(), reload);

    stop_live_daemon();
    std::thread::sleep(Duration::from_millis(50));

    let state = daemon_state(
        &block.frames,
        block.ascii_width,
        &block.content_lines,
        &block.config,
    );
    let mut out = stdout();
    let buffer = build_frame_buffer(
        &block.frames[0],
        &state,
        &block.content_lines,
        &block.config,
        block.force_plain_logo,
    );
    let _ = out.write_all(buffer.as_bytes());
    move_to_prompt(&mut out, &state);
    let _ = out.flush();

    let Some(pid) = spawn_worker(WORKER_LIVE) else {
        restore_terminal();
        return;
    };
    let files = daemon_files(true);
    write_pid_file(&files.pid, pid);
    write_rows_file(&files.rows, state.block_height);
}
