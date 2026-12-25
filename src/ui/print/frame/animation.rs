use super::geometry::{MIN_FRAME_DELAY_MS, compute_frame_geometry};
use super::lines::render_frame;
use crate::config::Config;
use crate::plugins::AnimationFrame;
use crossterm::cursor::{Hide, MoveUp, Show};
use crossterm::execute;
use crossterm::style::Print;
use crossterm::terminal::{Clear, ClearType};
use std::io::stdout;
use std::time::{Duration, Instant};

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
