use super::super::reload::ReloadWatch;
use super::config::{live_config, live_modules};
use super::content::build_content_lines;
use crate::config::{Config, load_config};
use crate::info::Info;
use crate::plugins::AnimationFrame;
use crate::ui::logo;

pub(in crate::ui::win_daemon::live) struct LiveBlock {
    pub(in crate::ui::win_daemon::live) frames: Vec<AnimationFrame>,
    pub(in crate::ui::win_daemon::live) ascii_width: usize,
    pub(in crate::ui::win_daemon::live) force_plain_logo: bool,
    pub(in crate::ui::win_daemon::live) config: Config,
    pub(in crate::ui::win_daemon::live) content_lines: Vec<String>,
    reload: bool,
    watch: ReloadWatch,
}

impl LiveBlock {
    pub(in crate::ui::win_daemon::live) fn build(
        config: &Config,
        config_path: Option<&str>,
        reload: bool,
    ) -> Self {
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

    pub(in crate::ui::win_daemon::live) fn refresh_content(&mut self) {
        let fresh = Info::with_config(&self.config, false).0;
        self.content_lines = build_content_lines(&fresh, &self.config, self.ascii_width);
    }

    pub(in crate::ui::win_daemon::live) fn maybe_reload(
        &mut self,
        config_path: Option<&str>,
    ) -> bool {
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
