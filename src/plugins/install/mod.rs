mod artifact;
mod build;
mod cargo;
mod direct;
mod remote;
mod source;

pub(crate) use build::build_and_install_plugin;
pub use direct::install_plugin;

#[cfg(test)]
use std::fs;

#[cfg(test)]
mod tests;
