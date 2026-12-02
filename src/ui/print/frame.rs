use super::{DEFAULT_LOGO_COLOR, LOGO_INFO_GAP, truncate_line, visible_width};
use crate::config::Config;
use crate::plugins::AnimationFrame;
use crossterm::cursor::{Hide, MoveUp, Show};
use crossterm::execute;
use crossterm::style::{Print, ResetColor, SetForegroundColor};
use crossterm::terminal::{Clear, ClearType, size};
use std::io::{Stdout, stdout};
use std::time::{Duration, Instant};
use xfetch_effect_api::EffectFrame;

pub(super) const MIN_FRAME_DELAY_MS: u64 = 1;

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
    let term_width = size().map(|(w, _)| w as usize).unwrap_or(80).max(1);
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

pub fn render_frame(
    out: &mut Stdout,
    frame: &AnimationFrame,
    geometry: &FrameGeometry,
    content_lines: &[String],
    config: &Config,
    force_plain_logo: bool,
) {
    for i in 0..geometry.max_lines {
        let ascii_line = frame.lines.get(i).map(|line| line.as_str()).unwrap_or("");
        print_logo_line(
            out,
            ascii_line,
            geometry.max_logo_width,
            config,
            force_plain_logo,
        );
        let _ = execute!(out, Print(LOGO_INFO_GAP));
        if i < content_lines.len() {
            let line = truncate_line(&content_lines[i], geometry.available_content_width);
            let _ = execute!(out, Print(&line));
        }
        let _ = execute!(out, Print("\n"));
    }
}

pub(crate) fn print_animated_output(
    frames: &[AnimationFrame],
    ascii_width: usize,
    content_lines: &[String],
    config: &Config,
    force_plain_logo: bool,
    duration_ms: Option<u64>,
    loop_enabled: bool,
) {
    if frames.is_empty() {
        return;
    }

    let mut out = stdout();
    let geometry = compute_frame_geometry(frames, ascii_width, content_lines, config);
    let start = Instant::now();
    let duration_limit = duration_ms.map(Duration::from_millis);
    let loop_enabled = loop_enabled && duration_limit.is_some();
    let mut frame_index = 0;
    let mut first_frame = true;
    let scroll_margin = geometry.scroll_margin as u16;

    let _ = execute!(out, Hide);

    for _ in 0..scroll_margin {
        let _ = execute!(out, Print("\n"));
    }
    let _ = execute!(out, MoveUp(scroll_margin));

    loop {
        let frame = &frames[frame_index];

        if !first_frame {
            let _ = execute!(out, MoveUp(scroll_margin));
            let _ = execute!(out, Clear(ClearType::FromCursorDown));
        }

        render_frame(
            &mut out,
            frame,
            &geometry,
            content_lines,
            config,
            force_plain_logo,
        );

        let delay = std::cmp::max(MIN_FRAME_DELAY_MS, frame.delay_ms);
        std::thread::sleep(Duration::from_millis(delay));

        if !loop_enabled {
            if frame_index + 1 >= frames.len() {
                break;
            }
        } else if let Some(limit) = duration_limit
            && start.elapsed() >= limit
        {
            break;
        }

        frame_index = (frame_index + 1) % frames.len();
        first_frame = false;
    }

    let _ = execute!(out, Show);
}

/// Plays intro effects over the content column, then settles on the real
/// content. `logo_frames` holds the logo (animate when more than one frame);
/// `effect_sequences` are the per-frame content states returned by each effect
/// plugin, played in order; `final_content` is the real rendered lines shown
/// at the end.
pub(crate) fn print_effect_output(
    logo_frames: &[AnimationFrame],
    ascii_width: usize,
    effect_sequences: &[Vec<EffectFrame>],
    final_content: &[String],
    config: &Config,
    force_plain_logo: bool,
) {
    let total_frames: usize = effect_sequences.iter().map(|seq| seq.len()).sum();
    if total_frames == 0 {
        return;
    }

    let mut out = stdout();
    let geometry = compute_frame_geometry(logo_frames, ascii_width, final_content, config);
    let scroll_margin = geometry.scroll_margin as u16;
    let mut first = true;
    let mut frame_index = 0usize;

    let _ = execute!(out, Hide);
    for _ in 0..scroll_margin {
        let _ = execute!(out, Print("\n"));
    }
    let _ = execute!(out, MoveUp(scroll_margin));

    for effect_frames in effect_sequences {
        for effect_frame in effect_frames {
            if !first {
                let _ = execute!(out, MoveUp(scroll_margin));
                let _ = execute!(out, Clear(ClearType::FromCursorDown));
            }

            let logo_frame = &logo_frames[frame_index % logo_frames.len()];
            render_frame(
                &mut out,
                logo_frame,
                &geometry,
                &effect_frame.lines,
                config,
                force_plain_logo,
            );

            let delay = std::cmp::max(MIN_FRAME_DELAY_MS, effect_frame.delay_ms);
            std::thread::sleep(Duration::from_millis(delay));
            first = false;
            frame_index += 1;
        }
    }

    // Settle: re-render the exact final content so the result is identical to
    // a plain fetch (the last effect may end slightly off).
    let _ = execute!(out, MoveUp(scroll_margin));
    let _ = execute!(out, Clear(ClearType::FromCursorDown));
    render_frame(
        &mut out,
        &logo_frames[0],
        &geometry,
        final_content,
        config,
        force_plain_logo,
    );

    let _ = execute!(out, Show);
}

pub(super) fn print_logo_line(
    out: &mut Stdout,
    ascii_line: &str,
    ascii_width: usize,
    config: &Config,
    force_plain_logo: bool,
) {
    let is_custom_ascii =
        config.no_color || force_plain_logo || config.ascii.is_some() || config.logo_path.is_some();
    let visible_len = visible_width(ascii_line);
    let padding = ascii_width.saturating_sub(visible_len);

    if is_custom_ascii {
        let _ = execute!(out, Print(format!("{}{}", ascii_line, " ".repeat(padding))));
    } else {
        let _ = execute!(
            out,
            SetForegroundColor(DEFAULT_LOGO_COLOR),
            Print(format!("{}{}", ascii_line, " ".repeat(padding))),
            ResetColor
        );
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
