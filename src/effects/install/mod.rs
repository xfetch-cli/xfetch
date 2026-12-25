//! Effect installer (`xfetch effects install`), mirror of the plugin
//! installer: builds an effect crate and copies its binary to
//! `~/.config/xfetch/effects/`.

mod artifact;
mod build;
mod cargo;
mod direct;
mod remote;
mod source;

pub(crate) use build::build_and_install_effect;
pub use direct::install_effect;
