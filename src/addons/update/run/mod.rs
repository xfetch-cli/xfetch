//! Update flow for installed addons.

mod flow;
mod install_source;
mod method;
mod options;
mod origin;
mod prebuilt;
mod resolve;
mod source;
mod status;
mod target;

#[cfg(test)]
mod tests;

pub use flow::run;
pub use options::UpdateOptions;
