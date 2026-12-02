//! Sanitized config, Info cache and preview composition.

use super::draw::fit_ansi;
use super::logo::{self, ConfiguredLogo};
use super::modules;
use super::platform;
use crate::config::Config;
use crate::info::Info;
use crate::ui::get_content_lines;
use crate::ui::nodes::prepare_render_tree;
use console::strip_ansi_codes;
use std::collections::HashSet;

pub(crate) struct PreviewCache {
    info: Option<Info>,
    probed_modules: HashSet<String>,
    logo: Option<ConfiguredLogo>,
    logo_signature: String,
    force_no_cache: bool,
}

impl PreviewCache {
    pub(crate) fn new() -> Self {
        Self {
            info: None,
            probed_modules: HashSet::new(),
            logo: None,
            logo_signature: String::new(),
            force_no_cache: false,
        }
    }

    pub(crate) fn reset(&mut self) {
        self.info = None;
        self.probed_modules.clear();
        self.logo = None;
        self.logo_signature.clear();
        self.force_no_cache = true;
    }

    fn ensure_info(&mut self, config: &Config) {
        let needed: HashSet<String> = modules::flatten(&config.modules).into_iter().collect();
        if self.info.is_some() && needed.is_subset(&self.probed_modules) {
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
        match self.logo(config) {
            Some(ConfiguredLogo::Ascii { lines, width }) => {
                logo_width = *width;
                logo_lines = lines.clone();
            }
            Some(ConfiguredLogo::Image(path)) => {
                let max_cols = platform::logo_width_cells(width, width.saturating_sub(20));
                if let Some(lines) = logo::image_lines(path, max_cols, height.max(1)) {
                    if !lines.is_empty() {
                        logo_width = lines
                            .iter()
                            .map(|line| console::measure_text_width(&strip_ansi_codes(line)))
                            .max()
                            .unwrap_or(0);
                        logo_lines = lines;
                    }
                } else {
                    logo_lines = vec![format!("[image logo: {}]", path.display())];
                }
            }
            Some(ConfiguredLogo::UnsupportedSvg(path)) => {
                logo_lines = vec![format!("[SVG logo: {}]", path.display())];
            }
            None => {}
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Arrangement {
    ContentOnly,
    LogoLeft,
    LogoRight,
    StackedFirst,
    StackedLast,
}

struct PreviewStyle {
    layout: String,
    hide_logo: bool,
}

impl PreviewStyle {
    fn from_config(config: &Config) -> Self {
        let layout = config
            .layout
            .clone()
            .unwrap_or_else(|| "default".to_string());
        Self {
            hide_logo: layout == "minimal",
            layout,
        }
    }

    fn arrangement(
        &self,
        logo_width: usize,
        gap: usize,
        width: usize,
        has_logo: bool,
    ) -> Arrangement {
        if !has_logo {
            return Arrangement::ContentOnly;
        }
        if self.hide_logo {
            return Arrangement::ContentOnly;
        }
        if self.layout == "horizontal" {
            return Arrangement::StackedFirst;
        }
        if self.layout == "bottom" {
            return Arrangement::StackedLast;
        }
        let fits = logo_width + gap + 10 <= width;
        if self.layout == "right" {
            return if fits {
                Arrangement::LogoRight
            } else {
                Arrangement::StackedFirst
            };
        }
        if fits {
            Arrangement::LogoLeft
        } else {
            Arrangement::StackedFirst
        }
    }
}

fn compose(
    content: &[String],
    logo_width: usize,
    logo_lines: &[String],
    gap: usize,
    arrangement: Arrangement,
    width: usize,
    height: usize,
) -> Vec<String> {
    if logo_lines.is_empty() || arrangement == Arrangement::ContentOnly {
        return content
            .iter()
            .take(height)
            .map(|line| fit_ansi(line, width))
            .collect();
    }

    let mut lines = Vec::new();
    match arrangement {
        Arrangement::LogoLeft | Arrangement::LogoRight => {
            let content_width = width.saturating_sub(logo_width + gap);
            let rows = logo_lines.len().max(content.len());
            for row in 0..rows {
                let logo = logo_lines
                    .get(row)
                    .map(|line| fit_ansi(line, logo_width))
                    .unwrap_or_else(|| " ".repeat(logo_width));
                let content = content
                    .get(row)
                    .map(|line| fit_ansi(line, content_width))
                    .unwrap_or_else(|| " ".repeat(content_width));
                let gap = " ".repeat(gap);
                if arrangement == Arrangement::LogoLeft {
                    lines.push(format!("{logo}{gap}{content}"));
                } else {
                    lines.push(format!("{content}{gap}{logo}"));
                }
            }
        }
        Arrangement::StackedFirst | Arrangement::StackedLast => {
            let (first, second) = if arrangement == Arrangement::StackedFirst {
                (logo_lines, content)
            } else {
                (content, logo_lines)
            };
            for line in first {
                lines.push(fit_ansi(line, width));
            }
            if !second.is_empty() {
                lines.push(String::new());
                for line in second {
                    lines.push(fit_ansi(line, width));
                }
            }
        }
        Arrangement::ContentOnly => unreachable!(),
    }
    lines.truncate(height);
    lines
}

fn logo_signature(config: &Config) -> String {
    let mtime = |path: &Option<String>| {
        path.as_deref()
            .and_then(|path| std::fs::metadata(crate::ui::expand_path(path)).ok())
            .and_then(|meta| meta.modified().ok())
            .map(|time| format!("{time:?}"))
            .unwrap_or_default()
    };
    format!(
        "{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{}|{}",
        config.logo_path,
        config.ascii,
        config.logo_type,
        config.logo_width,
        config.logo_height,
        config.logo_padding,
        config.logo_color,
        config.logo_colors,
        config.show_colors,
        mtime(&config.logo_path),
        mtime(&config.ascii),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compose_without_logo_keeps_content() {
        let content = vec!["one".to_string(), "two".to_string()];
        assert_eq!(
            compose(&content, 0, &[], 2, Arrangement::ContentOnly, 10, 4),
            vec!["one       ", "two       "]
        );
    }

    #[test]
    fn compose_side_by_side_when_there_is_room() {
        let content = vec!["content".to_string()];
        let logo = vec!["logo".to_string()];
        let lines = compose(&content, 4, &logo, 2, Arrangement::LogoLeft, 40, 3);
        assert!(lines[0].starts_with("logo  content"));
    }

    #[test]
    fn layout_controls_logo_placement() {
        for (layout, expected) in [
            ("minimal", Arrangement::ContentOnly),
            ("right", Arrangement::LogoRight),
            ("horizontal", Arrangement::StackedFirst),
            ("bottom", Arrangement::StackedLast),
        ] {
            let config = Config {
                layout: Some(layout.to_string()),
                ..Config::default()
            };
            assert_eq!(
                PreviewStyle::from_config(&config).arrangement(4, 2, 80, true),
                expected
            );
        }
    }

    #[test]
    fn compose_stacks_when_narrow() {
        let content = vec!["content".to_string()];
        let logo = vec!["logo".to_string()];
        let lines = compose(&content, 12, &logo, 2, Arrangement::StackedFirst, 20, 4);
        assert_eq!(lines[0].trim(), "logo");
        assert_eq!(lines[2].trim(), "content");
    }
}
