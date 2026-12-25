use super::super::state::LiveBlock;
use crate::ui::print::{DaemonState, build_daemon_frame_buffer, daemon_prepare};
use std::io::Write;

pub(super) fn prepare_state(block: &LiveBlock) -> DaemonState {
    daemon_prepare(
        &block.frames,
        block.ascii_width,
        &block.content_lines,
        &block.config,
    )
}

pub(super) fn flush_frame(
    out: &mut impl Write,
    block: &LiveBlock,
    state: &DaemonState,
    frame_index: usize,
) -> bool {
    let frame = &block.frames[frame_index];
    let buffer = build_daemon_frame_buffer(
        frame,
        state,
        &block.content_lines,
        &block.config,
        block.force_plain_logo,
    );
    out.write_all(buffer.as_bytes()).is_ok() && out.flush().is_ok()
}
