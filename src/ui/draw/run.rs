use crate::config::Config;
use crate::info::Info;
use crate::ui::nodes::prepare_render_tree;
use crate::ui::{layout, logo, print};
use console::strip_ansi_codes;
use std::io::stdout;

use super::animation::try_print_animation;
use super::effects::try_print_effects;
use super::output::print_final;

pub fn draw(info: &Info, config: &Config) {
    let _stdout = stdout();

    let nodes = prepare_render_tree(info, &config.modules, config);

    let right = layout::is_right(config.layout.as_ref());
    let term_width = crossterm::terminal::size()
        .map(|(w, _)| w as usize)
        .unwrap_or(80);
    let term_width = if term_width == 0 { 80 } else { term_width };
    let (mut ascii_lines, image_printed, ascii_width, image_height) =
        if right && logo::is_image_logo(config) {
            logo::get_logo_data_right(config, term_width)
        } else {
            logo::get_logo_data(config)
        };
    let gap_base = config.logo_gap.unwrap_or(12) as usize;
    let gap = console::measure_text_width(print::LOGO_INFO_GAP) + gap_base;
    let mut available_width = term_width.saturating_sub(ascii_width + gap);
    if !right && available_width < 10 && term_width > 40 {
        available_width = term_width.saturating_sub(ascii_width.max(12));
    }

    let mut content_lines = layout::get_content_lines(&nodes, config, Some(available_width));

    if config.no_color {
        ascii_lines = ascii_lines
            .iter()
            .map(|line| strip_ansi_codes(line).to_string())
            .collect();
        content_lines = content_lines
            .iter()
            .map(|line| strip_ansi_codes(line).to_string())
            .collect();
    }

    content_lines = crate::layers::run_post_render_hooks(config, content_lines);
    if config.no_color {
        content_lines = content_lines
            .iter()
            .map(|line| strip_ansi_codes(line).to_string())
            .collect();
    }

    if try_print_effects(
        config,
        right,
        image_printed,
        &ascii_lines,
        ascii_width,
        &content_lines,
    ) {
        return;
    }

    if try_print_animation(
        config,
        right,
        image_printed,
        &ascii_lines,
        ascii_width,
        &content_lines,
    ) {
        return;
    }

    print_final(
        ascii_lines,
        image_printed,
        ascii_width,
        image_height,
        content_lines,
        config,
        right,
    );
}
