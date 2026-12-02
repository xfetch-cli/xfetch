use super::style::apply_logo_style;
use crate::config::Config;
use crate::plugins::{AnimationFrame, run_logo_animation_plugin};
use crate::ui::frames::load_animation_frames;
use console::strip_ansi_codes;

/// Logo frames for a render pass: the configured `logo_animation` frames when
/// present, otherwise a single static frame. Returns `(frames,
/// force_plain_logo)` where `force_plain_logo` mirrors `image_printed`.
pub fn build_logo_frames(
    config: &Config,
    ascii_lines: &[String],
    image_printed: bool,
) -> (Vec<AnimationFrame>, bool) {
    if !image_printed
        && !ascii_lines.is_empty()
        && let Some(animation_config) = &config.logo_animation
        && let Some(plugin_name) = animation_config.plugin.as_deref()
    {
        let frame_sets = load_animation_frames(animation_config);
        if let Ok(mut frames) =
            run_logo_animation_plugin(plugin_name, animation_config, ascii_lines, frame_sets)
            && !frames.is_empty()
        {
            apply_logo_style(&mut frames, config);
            if !config.show_colors || config.no_color {
                for frame in &mut frames {
                    frame.lines = frame
                        .lines
                        .iter()
                        .map(|line| strip_ansi_codes(line).to_string())
                        .collect();
                }
            }
            return (frames, false);
        }
    }

    (
        vec![AnimationFrame::new(0, ascii_lines.to_vec())],
        image_printed,
    )
}
