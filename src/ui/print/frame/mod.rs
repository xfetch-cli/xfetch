mod animation;
mod effects;
mod geometry;
mod lines;

pub(crate) use animation::print_animated_output;
pub(crate) use effects::print_effect_output;
#[cfg(unix)]
pub(super) use geometry::MIN_FRAME_DELAY_MS;
pub use geometry::{FrameGeometry, compute_frame_geometry};
pub(super) use lines::print_logo_line;
#[allow(unused_imports)]
pub use lines::render_frame;
