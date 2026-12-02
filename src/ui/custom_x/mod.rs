mod render;
mod template;

pub use render::render_custom_x;
#[allow(unused_imports)]
pub use template::{CustomX, CustomXWidth};
#[cfg(test)]
pub(crate) use template::{render_template, visual_len};

#[cfg(test)]
use crate::config::Config;
#[cfg(test)]
use crate::ui::nodes::RenderNode;

#[cfg(test)]
mod tests;
