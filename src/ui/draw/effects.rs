use crate::config::Config;
use crate::ui::{logo, print};
use console::strip_ansi_codes;
use std::io::{IsTerminal, stdout};
use xfetch_effect_api::EffectFrame;

pub(super) fn try_print_effects(
    config: &Config,
    right: bool,
    image_printed: bool,
    ascii_lines: &[String],
    ascii_width: usize,
    content_lines: &[String],
) -> bool {
    let effects = config.effects_list();
    if right || image_printed || !stdout().is_terminal() || effects.is_empty() {
        return false;
    }
    let mut played: Vec<Vec<EffectFrame>> = Vec::new();
    for effect_cfg in &effects {
        match crate::effects::run_effect(effect_cfg, content_lines) {
            Ok(frames) if !frames.is_empty() => played.push(frames),
            Ok(_) => eprintln!(
                "Effect '{}' returned no frames; skipped.",
                effect_cfg.plugin.as_deref().unwrap_or("?")
            ),
            Err(err) => eprintln!(
                "Effect '{}' skipped: {}",
                effect_cfg.plugin.as_deref().unwrap_or("?"),
                err
            ),
        }
    }
    if played.is_empty() {
        return false;
    }
    if config.no_color {
        for frames in &mut played {
            for frame in frames {
                frame.lines = frame
                    .lines
                    .iter()
                    .map(|line| strip_ansi_codes(line).to_string())
                    .collect();
            }
        }
    }
    let (logo_frames, _) = logo::build_logo_frames(config, ascii_lines, image_printed);
    let force_plain = logo_frames.len() > 1;
    print::print_effect_output(
        &logo_frames,
        ascii_width,
        &played,
        content_lines,
        config,
        force_plain,
    );
    true
}
