use crate::config::Config;
use crate::info::Info;
use crate::plugins::{AnimationFrame, run_logo_animation_plugin};
use crate::ui::frames::load_animation_frames;
use crate::ui::layout;
use crate::ui::logo;
use crate::ui::nodes::prepare_render_tree;
use crate::ui::print::LOGO_INFO_GAP;
use console::strip_ansi_codes;
use std::io::{IsTerminal, stdout};

pub(super) fn prepare_frames(
    info: &Info,
    config: &Config,
) -> Option<(Vec<AnimationFrame>, usize, Vec<String>, bool)> {
    if !stdout().is_terminal() {
        return None;
    }

    let nodes = prepare_render_tree(info, &config.modules, config);
    let (ascii_lines, image_printed, ascii_width, _image_height) = logo::get_logo_data(config);

    let term_width = crossterm::terminal::size()
        .map(|(w, _)| w as usize)
        .unwrap_or(80);
    let gap_base = config.logo_gap.unwrap_or(12) as usize;
    let gap = console::measure_text_width(LOGO_INFO_GAP) + gap_base;
    let mut available_width = term_width.saturating_sub(ascii_width + gap);
    if available_width < 10 && term_width > 40 {
        available_width = term_width.saturating_sub(ascii_width.max(12));
    }

    let mut content_lines = layout::get_content_lines(&nodes, config, Some(available_width));
    if config.no_color {
        content_lines = content_lines
            .iter()
            .map(|line| strip_ansi_codes(line).to_string())
            .collect();
    }

    let animation_config = config.logo_animation.as_ref()?;
    let plugin_name = animation_config.plugin.as_deref()?;

    let frame_sets = load_animation_frames(animation_config);
    let Ok(mut frames) =
        run_logo_animation_plugin(plugin_name, animation_config, &ascii_lines, frame_sets)
    else {
        return None;
    };

    if frames.is_empty() {
        return None;
    }

    logo::apply_logo_style(&mut frames, config);

    if !config.show_colors || config.no_color {
        for frame in &mut frames {
            frame.lines = frame
                .lines
                .iter()
                .map(|line| strip_ansi_codes(line).to_string())
                .collect();
        }
    }

    let force_plain_logo = image_printed;
    Some((frames, ascii_width, content_lines, force_plain_logo))
}
