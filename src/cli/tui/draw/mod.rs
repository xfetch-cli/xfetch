//! Screen layout and text fitting. The preview may contain SGR colors; the
//! options list is plain text.

mod fit;
mod frame;
mod layout;
mod screen;

pub(crate) use fit::{fit_ansi, fit_plain};
pub(crate) use layout::{options_height, preview_height};
pub(crate) use screen::{Screen, draw};

#[cfg(test)]
use console::strip_ansi_codes;

#[cfg(test)]
mod tests;
