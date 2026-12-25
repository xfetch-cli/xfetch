use crate::config::Config;
use crate::plugins::run_logo_animation_plugin;
use crate::ui::frames::load_animation_frames;
use crate::ui::{logo, print};
use console::strip_ansi_codes;
use std::io::{IsTerminal, stdout};

pub(super) fn try_print_animation(
    config: &Config,
    right: bool,
    image_printed: bool,
    ascii_lines: &[String],
    ascii_width: usize,
    content_lines: &[String],
) -> bool {
    if right || image_printed || ascii_lines.is_empty() {
        return false;
    }
    let Some(animation_config) = &config.logo_animation else {
        return false;
    };
    let Some(plugin_name) = animation_config.plugin.as_deref() else {
        return false;
    };
    if !stdout().is_terminal() {
        return false;
    }
    let frame_sets = load_animation_frames(animation_config);
    let Ok(mut frames) =
        run_logo_animation_plugin(plugin_name, animation_config, ascii_lines, frame_sets)
    else {
        return false;
    };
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

    print::print_animated_output(
        &frames,
        ascii_width,
        content_lines,
        config,
        true,
        animation_config.duration_ms,
        animation_config.loop_enabled.unwrap_or(false),
    );
    true
}
