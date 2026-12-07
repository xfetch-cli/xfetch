use super::render::build_content_lines;
use crate::config::{Config, ModuleConfig, default_themes_dir, load_config};
use crate::info::Info;
use crate::info::platform::{LivePolicy, live_policy};
use crate::plugins::AnimationFrame;
use crate::ui::logo;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Module keys shown by the live daemon: the user's `daemon_live_modules` or
/// the platform's default live set.
pub(crate) fn live_modules(config: &Config, policy: &LivePolicy) -> Vec<String> {
    match &config.daemon_live_modules {
        Some(list) => list.clone(),
        None => policy.modules.iter().map(|s| s.to_string()).collect(),
    }
}

/// A `Config` whose modules are restricted to the live set. Everything else
/// (logo, colors, layout, daemon sizing) is inherited from the user config.
pub(crate) fn live_config(config: &Config, modules: &[String]) -> Config {
    let mut live = config.clone();
    live.modules = modules
        .iter()
        .map(|k| ModuleConfig::Simple(k.clone()))
        .collect();
    live
}

fn theme_file_path(name: &str) -> PathBuf {
    default_themes_dir().join(format!("{name}.jsonc"))
}

fn file_mtime(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).ok().and_then(|m| m.modified().ok())
}

/// Snapshot of the config + theme mtimes, used to detect edits.
#[derive(Default)]
pub(crate) struct ReloadWatch {
    config: Option<SystemTime>,
    theme: Option<SystemTime>,
}

impl ReloadWatch {
    pub(crate) fn snapshot(&mut self, config: &Config, config_path: Option<&str>) {
        self.config = config_path.and_then(|p| file_mtime(Path::new(p)));
        self.theme = config
            .theme
            .as_ref()
            .and_then(|t| file_mtime(&theme_file_path(t)));
    }

    pub(crate) fn changed(&self, config: &Config, config_path: Option<&str>) -> bool {
        let cfg_now = config_path.and_then(|p| file_mtime(Path::new(p)));
        let theme_now = config
            .theme
            .as_ref()
            .and_then(|t| file_mtime(&theme_file_path(t)));
        self.config != cfg_now || self.theme != theme_now
    }
}

/// Everything the live loop re-renders: logo frames, module lines and the
/// effective config, plus the hot-reload state.
pub(crate) struct LiveBlock {
    pub(crate) frames: Vec<AnimationFrame>,
    pub(crate) ascii_width: usize,
    pub(crate) force_plain_logo: bool,
    pub(crate) config: Config,
    pub(crate) content_lines: Vec<String>,
    reload: bool,
    watch: ReloadWatch,
}

impl LiveBlock {
    pub(crate) fn build(config: &Config, config_path: Option<&str>, reload: bool) -> Self {
        let policy = live_policy();
        let modules = live_modules(config, &policy);
        let live_cfg = live_config(config, &modules);
        let (ascii_lines, image_printed, ascii_width, _) = logo::get_logo_data(&live_cfg);
        let (frames, force_plain_logo) =
            logo::build_logo_frames(&live_cfg, &ascii_lines, image_printed);
        // The initial render probes the *live* module set (the `Info` from
        // `main` probed the full config modules, which may not cover them —
        // e.g. the datetime probe only runs when the key is requested).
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

    pub(crate) fn refresh_content(&mut self) {
        let fresh = Info::with_config(&self.config, false).0;
        self.content_lines = build_content_lines(&fresh, &self.config, self.ascii_width);
    }

    /// Re-applies the config file (and the active theme) when either mtime
    /// changed. Returns `true` when a reload happened.
    pub(crate) fn maybe_reload(&mut self, config_path: Option<&str>) -> bool {
        if !self.reload {
            return false;
        }
        let Some(cp) = config_path else {
            return false;
        };
        if !self.watch.changed(&self.config, Some(cp)) {
            return false;
        }

        let mut fresh = load_config(Some(cp.to_string()));
        crate::layers::run_pre_fetch_hooks(&mut fresh);
        self.watch.snapshot(&fresh, Some(cp));
        let policy = live_policy();
        let modules = live_modules(&fresh, &policy);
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
