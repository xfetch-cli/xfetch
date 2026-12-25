mod classify;
mod diagnostics;
mod load;

#[allow(unused_imports)]
pub(crate) use classify::is_image_file;
pub(super) use classify::is_kitty;
#[allow(unused_imports)]
pub(crate) use classify::is_svg_file;
pub(crate) use classify::{auto_logo_width, is_image_logo, printed_image_width};
pub(crate) use diagnostics::{LogoDiagnostics, diagnostics};
pub use load::get_logo_data;
pub(crate) use load::get_logo_data_right;
