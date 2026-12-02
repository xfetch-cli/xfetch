//! Value substitution and per-module derived fields.

mod fields;
mod value;

#[cfg(test)]
pub(crate) use fields::*;
#[cfg(test)]
pub(crate) use value::substitute;
pub use value::{format_gpu_list, format_packages, format_value};

#[cfg(test)]
mod tests;
