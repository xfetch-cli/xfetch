//! Pure loading and raster preview of the logo configured by the user.
//!
//! Unlike `ui::logo::load_logo`, this never falls back to the distro logo and
//! never prints to stdout. Images are converted to ANSI truecolor half-blocks
//! so they can be composed inside a TUI pane on Linux, macOS and Windows.

mod load;
mod raster;
mod style;

pub(crate) use load::{ConfiguredLogo, load};
pub(crate) use raster::image_lines;
#[allow(unused_imports)]
pub(crate) use raster::image_to_lines;

#[cfg(test)]
mod tests;
