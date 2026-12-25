mod render;
mod subst;

pub use render::{format_gpu_list, format_packages, format_value};
#[cfg(test)]
pub(crate) use subst::substitute;
