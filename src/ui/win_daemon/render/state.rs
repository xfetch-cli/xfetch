use crate::config::Config;
use crate::plugins::AnimationFrame;
use crate::ui::print::{FrameGeometry, compute_frame_geometry};
use crossterm::terminal::size;

pub(in crate::ui::win_daemon) struct DaemonState {
    pub(in crate::ui::win_daemon) geometry: FrameGeometry,
    pub(in crate::ui::win_daemon) block_height: u16,
    pub(in crate::ui::win_daemon) term_height: u16,
    pub(in crate::ui::win_daemon) scale: f64,
}

pub(in crate::ui::win_daemon) fn daemon_state(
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

pub(in crate::ui::win_daemon) fn scale_index(
    row: u16,
    source_len: usize,
    state: &DaemonState,
) -> usize {
    if source_len == 0 {
        return usize::MAX;
    }
    if state.scale <= 1.0 {
        return row as usize;
    }
    let pos = (row as f64) * state.scale;
    (pos as usize).min(source_len - 1)
}
