use super::super::render::build_content_lines;
use super::config::{live_config, live_modules};
use super::watch::ReloadWatch;
use crate::config::{Config, load_config};
use crate::info::Info;
use crate::info::platform::live_policy;
use crate::plugins::AnimationFrame;
use crate::ui::logo;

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
