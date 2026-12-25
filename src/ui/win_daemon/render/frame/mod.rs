mod buffer;
mod row;
mod truncate;

pub(in crate::ui::win_daemon) use buffer::{build_frame_buffer, move_to_prompt};
#[cfg(test)]
pub(in crate::ui::win_daemon) use truncate::truncate_line;
