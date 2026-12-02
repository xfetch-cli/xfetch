mod animated;
mod frame;
mod state;

pub use animated::draw_daemon;
pub(super) use frame::{build_frame_buffer, move_to_prompt};
pub(super) use state::daemon_state;

#[cfg(test)]
pub(super) use frame::truncate_line;
#[cfg(test)]
pub(super) use state::{DaemonState, scale_index};
