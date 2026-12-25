mod text;

pub(super) use text::{DEFAULT_LOGO_COLOR, visible_width};
pub(crate) use text::{LOGO_INFO_GAP, truncate_line};

#[cfg(unix)]
mod daemon;
mod frame;
mod output;
#[cfg(unix)]
mod terminal;
#[cfg(all(test, unix))]
mod tests;

#[cfg(unix)]
pub use daemon::{
    DaemonState, build_daemon_frame_buffer, daemon_move_to_prompt, daemon_prepare,
    print_daemon_output,
};
#[allow(unused_imports)]
pub use frame::{FrameGeometry, compute_frame_geometry};
pub(crate) use frame::{print_animated_output, print_effect_output};
pub use output::{print_output, print_output_right, print_stacked_output};
#[cfg(unix)]
pub use terminal::{restore_terminal, terminal_hung_up};
