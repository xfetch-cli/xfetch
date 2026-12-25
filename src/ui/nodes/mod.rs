mod palette;
mod plugin;
mod tree;
mod value;

pub(crate) use palette::format_palette;
#[allow(unused_imports)]
pub use tree::{DEFAULT_MODULE_ICON, RenderNode, prepare_render_tree};
pub(crate) use value::get_module_value;

#[cfg(test)]
use crate::config::ModuleConfig;

//tests
#[cfg(test)]
mod tests;
