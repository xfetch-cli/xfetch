use super::super::{LOGO_INFO_GAP, visible_width};
use crate::config::Config;
use crate::plugins::AnimationFrame;

pub const MIN_FRAME_DELAY_MS: u64 = 1;

pub struct FrameGeometry {
    pub max_logo_width: usize,
    pub max_lines: usize,
    pub available_content_width: usize,
    pub scroll_margin: usize,
}

pub fn compute_frame_geometry(
    frames: &[AnimationFrame],
    ascii_width: usize,
    content_lines: &[String],
    config: &Config,
) -> FrameGeometry {
    let max_logo_width = max_frame_width(frames, ascii_width);
    let max_logo_lines = frames
        .iter()
        .map(|frame| frame.lines.len())
        .max()
        .unwrap_or(0);
    let max_lines = std::cmp::max(max_logo_lines, content_lines.len());

    // Some pseudo-terminals report a zero width (CI, `script` without stty);
    // clamp so the geometry math below never divides by zero.
    let term_width = crate::ui::terminal_size()
        .map(|(w, _)| w as usize)
        .unwrap_or(80)
        .max(1);
    let gap_base = config.logo_gap.unwrap_or(12) as usize;
    let gap_len = console::measure_text_width(LOGO_INFO_GAP) + gap_base;
    let max_content_width = content_lines
        .iter()
        .map(|l| visible_width(l))
        .max()
        .unwrap_or(0);
    let available_content_width = term_width.saturating_sub(max_logo_width + gap_len);
    let line_physical_width = max_logo_width + gap_len + max_content_width;
    let wraps = line_physical_width.div_ceil(term_width);
    let physical_lines = max_lines * std::cmp::max(1, wraps);
    let scroll_margin = physical_lines + 4;

    FrameGeometry {
        max_logo_width,
        max_lines,
        available_content_width,
        scroll_margin,
    }
}

fn max_frame_width(frames: &[AnimationFrame], fallback: usize) -> usize {
    let mut max_width = fallback;
    for frame in frames {
        for line in &frame.lines {
            let width = visible_width(line);
            if width > max_width {
                max_width = width;
            }
        }
    }
    max_width
}
