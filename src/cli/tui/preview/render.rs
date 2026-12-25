use super::cache::PreviewCache;
use super::compose::{Arrangement, PreviewStyle, compose};
use super::logo_lines::logo_lines;
use crate::config::Config;
use crate::ui::get_content_lines;
use crate::ui::nodes::prepare_render_tree;

impl PreviewCache {
    pub(crate) fn render(&mut self, config: &Config, width: usize, height: usize) -> Vec<String> {
        self.ensure_info(config);
        let Some(info) = self.info.as_ref() else {
            return Vec::new();
        };
        let nodes = prepare_render_tree(info, &config.modules, config);

        let (logo_width, mut logo_lines) = logo_lines(self, config, width, height);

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
