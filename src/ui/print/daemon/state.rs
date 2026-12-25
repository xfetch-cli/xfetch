use super::super::frame::{FrameGeometry, compute_frame_geometry};
use crate::config::Config;
use crate::plugins::AnimationFrame;
use crossterm::cursor::MoveTo;
use crossterm::execute;
use crossterm::terminal::size;
use std::io::Stdout;

#[cfg(unix)]
pub struct DaemonState {
    pub geometry: FrameGeometry,
    pub block_height: u16,
    pub term_height: u16,
    pub scale: f64,
}

#[cfg(unix)]
pub fn daemon_prepare(
    frames: &[AnimationFrame],
    ascii_width: usize,
    content_lines: &[String],
    config: &Config,
) -> DaemonState {
    let geometry = compute_frame_geometry(frames, ascii_width, content_lines, config);
    let term_height = size().map(|(_, h)| h).unwrap_or(24);
    let min_free_rows = config.daemon_min_rows.unwrap_or(6) as u16;

    let natural_height = geometry.scroll_margin.saturating_sub(4) as u16;
    let max_height = term_height.saturating_sub(min_free_rows).max(1);

    let (block_height, scale) = if natural_height > max_height {
        (max_height, natural_height as f64 / max_height as f64)
    } else {
        (natural_height, 1.0)
    };

    DaemonState {
        geometry,
        block_height: block_height.max(1),
        term_height,
        scale,
    }
}

#[cfg(unix)]
pub fn daemon_move_to_prompt(out: &mut Stdout, state: &DaemonState) {
    let _ = execute!(out, MoveTo(0, state.block_height));
}
