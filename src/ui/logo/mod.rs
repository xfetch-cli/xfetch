mod frames;
mod print;
mod source;
mod style;

pub use frames::build_logo_frames;
pub use source::get_logo_data;
pub(crate) use source::{LogoDiagnostics, diagnostics, get_logo_data_right, is_image_logo};
#[allow(unused_imports)]
pub(crate) use source::{auto_logo_width, is_image_file};
#[cfg(test)]
pub(crate) use source::{is_svg_file, printed_image_width};
pub use style::apply_logo_style;

#[cfg(test)]
mod tests;
