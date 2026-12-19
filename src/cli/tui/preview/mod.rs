//! Sanitized config, Info cache and preview composition.

mod compose;
mod policy;
mod signature;

use super::logo::{self, ConfiguredLogo};
use super::modules;
use super::platform;
use crate::config::Config;
use crate::info::Info;
use crate::ui::get_content_lines;
use crate::ui::nodes::prepare_render_tree;
use console::strip_ansi_codes;
use std::collections::HashSet;

use compose::{Arrangement, PreviewStyle, compose};
pub(crate) use policy::apply_execution_policy;
use signature::logo_signature;

pub(crate) struct PreviewCache {
    info: Option<Info>,
    probed_modules: HashSet<String>,
    probe_signature: String,
    logo: Option<ConfiguredLogo>,
    logo_signature: String,
    image_cache: Option<(String, Vec<String>)>,
    force_no_cache: bool,
}

impl PreviewCache {
    pub(crate) fn new() -> Self {
        Self {
            info: None,
            probed_modules: HashSet::new(),
            probe_signature: String::new(),
            logo: None,
            logo_signature: String::new(),
            image_cache: None,
            force_no_cache: false,
        }
    }

    pub(crate) fn refresh(&mut self) {
        self.invalidate_info(true);
    }

    pub(crate) fn invalidate_info(&mut self, force_no_cache: bool) {
        self.info = None;
        self.probed_modules.clear();
        self.probe_signature.clear();
        if force_no_cache {
            self.force_no_cache = true;
        }
    }

    fn ensure_info(&mut self, config: &Config) {
        let needed: HashSet<String> = modules::flatten(&config.modules).into_iter().collect();
        let signature = format!(
            "{:?}|{:?}|{:?}|{:?}",
            config.info_plugins,
            config.disable_cache,
            config.disable_ip_fetching,
            config.os_wsl_style
        );
        if self.info.is_some()
            && needed.is_subset(&self.probed_modules)
            && signature == self.probe_signature
        {
            return;
        }
        let no_cache = if self.force_no_cache {
            self.force_no_cache = false;
            let mut clone = config.clone();
            clone.disable_cache = Some(true);
            Some(clone)
        } else {
            None
        };
        let config = no_cache.as_ref().unwrap_or(config);
        let (info, _) = Info::with_config(config, false);
        self.info = Some(info);
        self.probed_modules = needed;
        self.probe_signature = signature;
    }

    fn logo(&mut self, config: &Config) -> Option<&ConfiguredLogo> {
        let signature = logo_signature(config);
        if signature != self.logo_signature {
            self.logo = logo::load(config);
            self.logo_signature = signature;
        }
        self.logo.as_ref()
    }

    pub(crate) fn render(&mut self, config: &Config, width: usize, height: usize) -> Vec<String> {
        self.ensure_info(config);
        let Some(info) = &self.info else {
            return Vec::new();
        };
        let nodes = prepare_render_tree(info, &config.modules, config);

        let mut logo_lines = Vec::new();
        let mut logo_width = 0;
        if let Some(configured) = self.logo(config).cloned() {
            match configured {
                ConfiguredLogo::Ascii { lines, width } => {
                    logo_width = width;
                    logo_lines = lines;
                }
                ConfiguredLogo::Image(path) => {
                    let max_cols = config
                        .logo_width
                        .map(|value| value as usize)
                        .unwrap_or_else(|| {
                            platform::logo_width_cells(width, width.saturating_sub(20))
                        })
                        .min(width.saturating_sub(2))
                        .max(1);
                    let max_rows = config
                        .logo_height
                        .map(|value| value as usize)
                        .unwrap_or(height)
                        .min(height)
                        .max(1);
                    let key = format!(
                        "{:?}|{:?}|{max_cols}|{max_rows}",
                        path,
                        std::fs::metadata(&path)
                            .and_then(|meta| meta.modified())
                            .ok()
                    );
                    let lines = match &self.image_cache {
                        Some((cached_key, lines)) if *cached_key == key => lines.clone(),
                        _ => {
                            let lines =
                                logo::image_lines(&path, max_cols, max_rows).unwrap_or_default();
                            self.image_cache = Some((key, lines.clone()));
                            lines
                        }
                    };
                    if lines.is_empty() {
                        logo_lines = vec![format!("[image logo: {}]", path.display())];
                    } else {
                        logo_width = lines
                            .iter()
                            .map(|line| console::measure_text_width(&strip_ansi_codes(line)))
                            .max()
                            .unwrap_or(0);
                        logo_lines = lines;
                    }
                }
                ConfiguredLogo::UnsupportedSvg(path) => {
                    logo_lines = vec![format!("[SVG logo: {}]", path.display())];
                }
                ConfiguredLogo::Missing(path) => {
                    logo_lines = vec![format!("[logo not found: {path}]")];
                }
            }
        }

        let style = PreviewStyle::from_config(config);
        if style.hide_logo {
            logo_lines.clear();
        }
        let gap = 2 + config.logo_gap.unwrap_or(12) as usize;
        let arrangement = style.arrangement(logo_width, gap, width, !logo_lines.is_empty());
        let content_width = match arrangement {
            Arrangement::LogoLeft | Arrangement::LogoRight => {
                width.saturating_sub(logo_width + gap)
            }
            Arrangement::ContentOnly | Arrangement::StackedFirst | Arrangement::StackedLast => {
                width
            }
        };
        let mut content = get_content_lines(&nodes, config, Some(content_width));
        if content.is_empty() {
            content.push("(no modules selected)".to_string());
        }
        compose(
            &content,
            logo_width,
            &logo_lines,
            gap,
            arrangement,
            width,
            height,
        )
    }
}

#[cfg(test)]
mod tests;
