mod artifact;
mod build;
mod cargo;
mod constants;
mod direct;
mod remote;
mod source;

pub(crate) use build::build_and_install_extension;
pub use direct::install_extension;
