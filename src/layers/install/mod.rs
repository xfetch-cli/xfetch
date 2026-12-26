mod build;
mod cleanup;
mod direct;
mod manifest;
mod native;
mod remote;
mod source;

#[cfg(all(test, any(windows, target_os = "linux")))]
mod tests;

pub use direct::install_layer;
#[allow(unused_imports)]
pub(super) use remote::repo_root_layer_source;
