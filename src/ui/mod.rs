pub mod custom_x;
#[cfg(unix)]
mod daemon;
mod draw;
mod frames;
mod image;
mod layout;
#[cfg(unix)]
mod live;
mod logo;
pub(crate) mod nodes;
#[cfg(unix)]
mod pidfile;
mod print;
mod public;
mod renders;
mod terminal;
#[cfg(windows)]
mod win_daemon;
mod x;

#[cfg(unix)]
pub use daemon::{draw_daemon, stop_daemon};
pub use draw::draw;
#[cfg(not(any(unix, windows)))]
pub use draw::{draw_daemon, draw_live_daemon, stop_daemon, stop_live_daemon};
pub(crate) use frames::load_animation_frames;
pub(crate) use layout::get_content_lines;
pub use layout::{LAYOUT_NAMES, is_known_layout};
#[cfg(unix)]
pub use live::{draw_live_daemon, stop_live_daemon};
pub(crate) use logo::LogoDiagnostics;
pub(crate) use print::truncate_line;
pub(crate) use public::{logo_diagnostics, preview_logo, print_custom_content, render_plain};
pub(crate) use renders::color_sgr;
pub(crate) use terminal::size as terminal_size;
#[cfg(windows)]
pub use win_daemon::{draw_daemon, draw_live_daemon, stop_daemon, stop_live_daemon};
pub(crate) use x::{expand_path, get_default_ascii};
